# Cloudflare sign-in and user directory

**Status:** Proposed. The owner reviews this plan before implementation.

## Glossary

| Term | Meaning |
| --- | --- |
| Durable Object (DO) | A Cloudflare service instance with private persistent storage. |
| OpenID Connect (OIDC) | A protocol that lets a provider confirm a user's identity. |
| OAuth 2.0 | An authorization protocol. GitHub uses it to grant access to its user profile service. |
| WebAssembly (Wasm) | The format that runs the Rust application inside the Worker. |
| Subject | The stable account identifier that a provider assigns. |
| Session | A revocable record that connects a browser to a local user. |
| Challenge | A short-lived request to prove control of an email address. |
| Magic link | A single-use link that lets its recipient confirm a sign-in. |

## User story and scope

A visitor opens one page and chooses Google, GitHub, an email link, or an emailed code.
Each successful method opens the same account page. The account page shows the identity and supports sign-out.
An administrator opens a separate page to inspect the persistent user directory.
A read-only directory meets the first demonstration goal. The panel shows account details, connected methods, account status, and creation dates.

Add a sibling example at `examples/cf-auth-demo`. Keep the D1 password example available for its existing callers.
Keep reusable identity checks and passwordless sign-in in `foundation_auth`. The example owns routing, templates, bindings, and administration policy.
Feature 13 stands alone. Features [10](../10-auth-ui-package/feature.md), [11](../11-auth-app/feature.md), and [12](../12-e2e-integration-tests/feature.md) cover the broader application.

## Review against the source

| Capability | Current evidence | Work for the demo |
| --- | --- | --- |
| Provider sign-in | [Social provider tests](../../../../backends/foundation_auth/tests/integration/social_upstream/mod.rs) exercise simulated providers. | Run Google OIDC and GitHub OAuth 2.0 through the Worker. Register exact callback addresses for each deployment. |
| Callback state | [Server builder](../../../../backends/foundation_auth/src/server/idp_server.rs) accepts an in-memory store. | Adapt the shared flow to durable state. Preserve expiry, browser binding, and atomic consumption. |
| Session cookies | [Cloudflare password example](../../../../examples/cf-login-app/src/lib.rs) uses the shared session manager with D1. | Reuse the session contract with object storage, host secrets, expiration, and server-side revocation. |
| Passwordless email | [Server handlers](../../../../backends/foundation_auth/src/server/handlers/core.rs) include password reset scaffolding. | Implement separate sign-in challenge creation, delivery, and redemption. |
| Account directory | [User model](../../../../backends/foundation_auth/src/server/models/user.rs) represents a user. Provider administration manages provider configuration. | Add a paginated user query and an explicit administrator policy. Check access on every directory request. |
| Object storage | [Cloudflare integration fixture](../../../../backends/foundation_db/integration/do_sql/src/lib.rs) runs against real object storage in the local runtime. | Use a named SQLite-backed object and versioned schema migrations. Verify restart behavior. |

## Screens

![Proposed sign-in screen](design/sign-in.png)

The sign-in page offers two providers and two email methods.
The email code screen accepts a code and offers a resend action after the configured delay.
The link opens a confirmation page. A deliberate submission completes the sign-in.
The account page shows the current user, the sign-in method, and a sign-out action.

![Proposed administrator directory](design/admin-users.png)

The directory shows users and their sign-in methods. The server applies the same administrator check to the page and its data.

## Request flow

```mermaid
flowchart LR
    Browser --> Worker
    Worker --> Object[Named authentication object]
    Object --> Store[(Object SQLite storage)]
    Object --> Auth[foundation_auth]
    Auth --> Provider[Google or GitHub]
    Object --> Mail[Email sender]
    Mail --> Inbox
    Inbox --> Browser
```

One object owns the demo directory and coordinates all four methods.

| Route | Behavior |
| --- | --- |
| GET /login | Show configured providers and email methods. |
| GET /auth/start/{provider} | Bind the request to this browser and redirect to the configured provider. |
| GET /auth/callback/{provider} | Validate the response, resolve the identity, and establish a session. |
| POST /auth/email/start | Create a link or code challenge and return a uniform response. |
| GET /auth/email/confirm | Show the link confirmation page. A preview request leaves the challenge usable. |
| POST /auth/email/confirm | Verify the submitted link proof or code. Issue a session after atomic redemption. |
| GET /account and POST /logout | Read the current account or revoke the current session. |
| GET /admin/users | Require an administrator session and show one page of user records. |

Persist users, provider identities, sessions, pending callbacks, email challenges, and attempt counters.
Use a unique provider and subject pair for each external identity.
Keep the email identity separate until the user proves control of both methods in an explicit linking flow.
Repeat sign-in with one identity returns the same local user. Matching display names or emails never grants administrator access.
Configure administrators through trusted provider and subject pairs. The object checks the stored identity on every administrator request.
Reject missing or malformed deployment secrets. Set secure, script-inaccessible session cookies and validate the origin of state-changing browser submissions.
Use a keyed verifier for short codes and links. Keep raw proofs out of storage, logs, and the admin page.
Apply configurable expiry, resend limits, and attempt limits. Bind codes to their challenge. Make concurrent redemption succeed once.
Store a challenge before delivery. On delivery failure, invalidate it and expose an operational error without revealing account membership.
Use the configured public origin for callback and link addresses.
Stream request and response bodies. Bound small form and provider responses before parsing.

## Worker briefs and acceptance

Before implementation delivery, fix the shared account authorization checks and load the existing password example key from a Worker secret.
Add tests for account ownership and missing secret configuration. [Account authorization](https://github.com/ewe-studios/ewe_platform/issues/1468) · [Example signing key](https://github.com/ewe-studios/ewe_platform/issues/1469)

1. **Provider and storage worker.** Compile the shared provider client on Wasm with the required features. Check Google token claims and GitHub's stable identifier.
   Connect the existing broker to [durable callback storage](https://github.com/ewe-studios/ewe_platform/issues/1470). Use the host context for time, randomness, and transport.
   Complete a callback after an object restart. Reject reused, expired, or browser-mismatched callbacks. Document private GitHub email behavior.
2. **Passwordless worker.** Add the shared challenge service with injected storage and mail delivery. Use a local capture mailbox for deterministic tests.
   Configure Cloudflare transactional email for the hosted example. Verify both delivery modes, resend, expiry, wrong codes, and concurrent redemption.
3. **Example and directory worker.** Add the Worker, object binding, migrations, templates, local setup, and deployment instructions.
   Use the session contract for every protected route. Test signed-out, ordinary, and administrator access.
   Confirm sign-out, persistence, pagination, and a directory with two different users.
4. **Verification worker.** Run browser tests with the local Workers runtime, persistent object storage, two provider fixtures, and the capture mailbox.
   Start from a clean checkout. Verify the account page after all four sign-in methods. Ensure failures fail the test command.
   Then verify both real provider callbacks and both emails in a controlled inbox against a configured deployment.
   Record the method, host, date, and observed result. Use sanitized screenshots. Keep fixture and live results distinct.

The hosted acceptance run needs registered Google and GitHub clients, callback addresses, a sender, and an administrator identity.
The free Cloudflare email service restricts delivery to verified destination addresses. A verified test inbox suffices for the demonstration.
[Cloudflare email service](https://developers.cloudflare.com/email-service/) · [Object storage](https://developers.cloudflare.com/durable-objects/best-practices/access-durable-objects-storage/)

Use the shared Mac Cargo target for all builds. Record the example commands and required configuration names in its readme.
