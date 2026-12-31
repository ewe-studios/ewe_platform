# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Platform owners, tenant administrators, and end users operate `foundation_auth` in standard web browsers.

- **Platform owner (SuperAdmin):** Initializes the instance, proves email control, and manages platform-wide tenants and security rules.
- **Tenant owner and administrator:** Creates tenant access rules, invites tenant members, and assigns roles within a tenant.
- **End user and tenant member:** Registers an account, signs in with a supported authentication method, and opens authorized tenant applications.

## Product Purpose

`foundation_auth` provides web authentication and a multi-tenant administrative workspace on Cloudflare Workers and the Cloudflare D1 database (D1).
The service gives multiple products one shared OpenID Connect (OIDC) Identity Provider (IdP) instead of separate login codebases.
Success means users authenticate reliably across four sign-in methods while administrators govern tenants with clear role boundaries.

## Positioning

`foundation_auth` separates user authentication pages from the central multi-tenant administration workspace.
Unlike generic single-tenant templates, the service enforces one sole SuperAdmin per instance and isolated tenant memberships inside D1.
Each authentication page and administrative panel works directly over Cloudflare Workers with zero external runtime dependencies.

## Operating Context

- **Separated authentication routes:** `/login` handles sign-in for existing accounts, and `/register` handles new account creation.
- **Administrative workspace route:** `/dashboard` serves the light-mode management console for platform ownership, tenants, members, invitations, captured email, audit records, and security settings.
- **Local demonstration workflow:** A built-in captured email inbox verifies magic links and six-digit codes locally. Operators need no external Simple Mail Transfer Protocol (SMTP) server.

## Capabilities and Constraints

- **Four authentication methods:** Users sign in or register using Password, Passkeys via Web Authentication (WebAuthn), Email magic link, or Email magic code.
- **Method isolation:** Each authentication method executes its own validation path so password rules never block passkey or email-only flows.
- **Multi-tenant data isolation:** D1 stores tenants, roles, invitations, sessions, and audit logs with strict tenant boundaries.
- **Self-contained front-end assets:** Pages render HyperText Markup Language (HTML), Cascading Style Sheets (CSS), and JavaScript (JS) locally. They embed Scalable Vector Graphics (SVG) icons directly without blocking external asset requests.
- **Cloudflare Workers target:** The server delivers lightweight page responses directly from WebAssembly (Wasm) Workers.

## Brand Commitments

The owner sets two visual references as binding contracts for the web interface:

- **Authentication split-screen reference:** [auth-split-reference.jpg](../references/auth-split-reference.jpg) binds the layout, visual balance, and interaction craft of `/login` and `/register`.
- **Administrative dashboard reference:** [admin-dashboard-reference.jpg](../references/admin-dashboard-reference.jpg) binds the shell, light-mode surfaces, and data presentation of `/dashboard`.

## Evidence on Hand

- [auth-split-reference.jpg](../references/auth-split-reference.jpg): Approved split-screen light-mode reference for `/login` and `/register`.
- [admin-dashboard-reference.jpg](../references/admin-dashboard-reference.jpg): Approved light-mode administrative workspace reference for `/dashboard`.
- [WORKBENCH.md](../../WORKBENCH.md) and [GOAL.md](../../GOAL.md): Confirmed product stories for platform ownership, tenant access, and tenant application sign-in.

## Product Principles

1. **Separate intent by route:** Keep sign-in on `/login`, account registration on `/register`, and administration on `/dashboard`.
2. **Preserve user context across methods:** Keep the typed email address when a user switches between Password, Passkeys, magic link, and magic code.
3. **Favor inline clarity:** Show validation errors, captured email previews, and administrative row actions inline without disruptive modal dialogs.
4. **Enforce least privilege:** Expose administrative views and actions only to authenticated accounts with matching platform or tenant permissions.

## Accessibility & Inclusion

All web pages target Web Content Accessibility Guidelines AA (WCAG AA) contrast (`4.5:1` minimum for normal text and readable labels).
Every interactive control supports keyboard navigation, visible focus rings, and descriptive Accessible Rich Internet Applications (ARIA) labels.
