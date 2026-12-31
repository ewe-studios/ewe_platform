# Discovery 01: launch scope

## Purpose

This document records the launch decisions across the discovery pages. It does not approve implementation.

## Glossary

| Term | Meaning |
| --- | --- |
| OpenID Connect (OIDC) | A protocol that lets an application verify a signed-in user. |
| Durable Object (DO) | A Cloudflare service with private persistent storage. |
| D1 | A managed Cloudflare database that uses SQLite. |
| Cedar | A policy language and evaluator for access decisions. |

## Launch outcome

The launch has one authentication backend, a web login app, and a web administration app. The backend serves standard OIDC over Hypertext Transfer Protocol (HTTP). It owns identity, linked sign-ins, sessions, and authorization decisions.

`foundation_auth_ui` provides the login app. `foundation_admin_ui` provides the separate administration app. Both use `ewe_ui` and the `foundation_ui_native` web renderer. The host supplies the theme. Embedded login is the default. Hosted login remains supported. The backend stays independent of both apps.

## User journeys

| Journey | Agreed behavior |
| --- | --- |
| Embedded login | The relying application mounts the login app. The app calls the shared issuer API. |
| Hosted login | The application redirects to the auth service. The service uses the same issuer and returns the user to the configured application. |
| Platform administration | An authorized operator uses the administration app to manage the company directory. |
| Company membership | A tenant administrator invites a recipient, normally by email. The recipient proves mailbox control, then chooses a sign-in method. |
| Company access | A person with explicit access selects a company and receives a session for its linked local account. |

## Sign-in and membership

The selected sign-in methods are X, Google, Facebook, emailed magic links, emailed tokens, and username/password. Phone proof remains optional if free delivery proves viable.

The main AuthApp accepts new members only by invitation or explicit addition after setup. A tenant administrator invites a recipient, normally by email. The recipient proves control of that mailbox before choosing a sign-in method. The chosen provider may return a different email address. Mailbox proof establishes invitation eligibility. Acceptance and completed sign-in activate the recipient’s tenant account.

A matching email does not link accounts. A signed-in person proves an existing method before adding another method. A Google subject remains linked to one local user per company when its email changes. Plus-addressed aliases remain separate users. A company may have local users without a main account.

Recovery stays outside the current scope. Recovery codes and an administrator override are not selected. Session revocation remains undecided.

## Ownership and company boundaries

- A fresh main database without a SuperAdmin record opens one-time setup. An unavailable database does not open setup.
- The deployer signs in, supplies the startup-only deployer secret, and proves the configured owner's mailbox with a token.
- A transaction creates the single SuperAdmin record and links it to the generated main user identifier. The database record closes setup.
- The main database holds the company directory. Each company has its own database and membership boundary.
- Provision the company database and linked local owner record before activating a company.
- A registered subdomain selects the company before sign-in. Its public sign-in page grants no company access.
- Link a main user to a company account only through explicit access. Use the stable main user identifier.
- The SuperAdmin has a linked local record in each company they enter. A company administrator grant does not grant SuperAdmin authority.
- Company roles use Cedar with local company attributes.

## Runtime and storage gate

The launch runtime gate is defined in [Discovery 05](05-runtime-acceptance.md). It requires the authentication flow and administration permission checks to pass in the Cloudflare Workers runtime before launch support is claimed.

The selected design uses D1 for account records and DO SQLite for session state. It requires D1 bookmarks across related reads and writes, plus reads that use current permissions. The full auth and Cedar flow has not passed as a combined runtime test. Pending sign-in state must survive restarts and must allow only one callback claim.

The login and administration apps may use separate or colocated DOs. This remains an operational choice.

## Launch evidence and limits

- `foundation_auth` has HTTP issuer routes and injectable SQL and key-value stores.
- `foundation_auth_ui` exports request and response types, but has no login screens or theme logic.
- The inspected checkout has no dedicated `foundation_admin_ui` crate.
- The Cloudflare login example uses D1 for its local account table and session storage. It is not a complete hosted issuer deployment.
- Provider fixtures do not prove live provider sign-in.

## Outside the current scope

- Account recovery and administrator recovery overrides.
- Required phone sign-in.
- Native login screens or a theme owned by the authentication platform.


## Evidence and history

The earlier research preserves provider details, platform comparisons, and original source evidence. These links record the current owner decisions and runtime gate:

- [Earlier research](../research.md)
- [Research status](../progress.md)
- [Ownership and tenancy](02-ownership-and-tenancy.md)
- [Sign-in and membership](03-login-and-membership.md)
- [Runtime and storage](04-runtime-and-storage.md)
- [Runtime acceptance gate](05-runtime-acceptance.md)
- [OIDC Core](https://openid.net/specs/openid-connect-core-1_0.html)

## Local source evidence

- [`foundation_auth` public exports](../../../backends/foundation_auth/src/lib.rs#L42-L103)
- [HTTP issuer route registration](../../../backends/foundation_auth/src/server/idp_server.rs#L166-L190)
- [Issuer SQL, cache, and clock seams](../../../backends/foundation_auth/src/server/storage.rs#L889-L920)
- [D1 login example initialization](../../../backends/foundation_auth/examples/cf-login-app/src/lib.rs#L53-L100)
- [Current auth UI crate](../../../backends/foundation_auth_ui/src/lib.rs)
- [Web renderer theme support](../../../backends/foundation_wasm_ui/docs/theming.md)

The source links describe the inspected checkout. They do not prove a complete deployment or live provider sign-in.
