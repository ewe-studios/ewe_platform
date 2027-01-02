---
status: planned
release: Release 01
---

# Ship the shared Auth Service user interfaces

## Glossary

- **Application Programming Interface (API):** A set of structured network routes that connect user interfaces to the authentication service.
- **Call to Action (CTA):** The primary button that starts or submits the main user action on a screen.
- **Cascading Style Sheets (CSS):** Style rules that control visual layout, color, spacing, and typography in a browser.
- **Cloudflare D1 database (D1):** The relational database that stores tenants, members, rules, and audit logs.
- **Content Security Policy (CSP):** A browser response header that limits which origins can embed or execute page content.
- **Domain-Specific Language (DSL):** Shared test step methods that express domain actions without raw browser commands.
- **Hypertext Markup Language (HTML):** The document structure that a browser renders for a web screen.
- **Identifier (ID):** A unique value that names a tenant, user, application, or instance.
- **JSON Web Key Set (JWKS):** The public key document that client applications use to verify signed tokens.
- **Key Performance Indicator (KPI):** A summary metric card shown on an overview screen.
- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **Tenant application:** An independent product application that relies on the authentication service for sign-in.
- **Uniform Resource Identifier (URI):** A formatted address string such as an authorized redirect address.
- **Uniform Resource Locator (URL):** A web address that opens a route or endpoint.
- **User Interface (UI):** The screens, controls, and visual layouts that people use in a browser.
- **WebAssembly (WASM):** A binary code format that runs Rust application logic inside a browser or worker runtime.
- **Web Authentication (WebAuthn):** The browser standard that creates and verifies device passkeys.

## Context

This story owns the shared `backends/foundation_auth_ui` crate for Release 01.
The crate builds all three authentication service UI surfaces on one shared component stack.
The stack uses `foundation_ui` (`features = ["web", "components"]`), `foundation_wasm_ui`, `foundation_signals`, and `foundation_ui_traits`.
`foundation_signals` uses `single_threaded` only on `target_family = "wasm"` for single-threaded WASM and `no_std` builds.
On native multi-threaded targets, `foundation_signals` enables `thread_safe` via target-gated Cargo dependencies.
The crate compiles stylesheets through `foundation_ui::theme::web_css_with_shell` with zero duplicated UI templates.

Independent tenant applications keep separate brands and designs outside `foundation_auth_ui`.
Specifically, `tenantapp-one` and `tenantapp-two` own distinct application layouts outside this crate.
Both applications are still built with `foundation_ui` and `ewe_ui` components and theme primitives.
Thin Cloudflare Worker shells under `backends/foundation_auth/examples/cf-hybrid-auth-stack/{web-ui,admin-ui,tenant-portal}` mount `foundation_auth_ui`.
Today `web-ui` exists with standalone HTML templates under `templates/`.
Implementation replaces those templates and adds the thin `admin-ui` and `tenant-portal` shells.

Each surface inherits an owner-approved design direction:

- Feature `00` uses **Quiet Precision Paper** from [DESIGN.md](../../design/core/DESIGN.md) and [auth-split-reference.jpg](../../design/references/auth-split-reference.jpg).
- Feature `01` uses **Quiet Precision Paper** from [DESIGN.md](../../design/core/DESIGN.md) and [admin-dashboard-reference.jpg](../../design/references/admin-dashboard-reference.jpg).
- Feature `02` uses **Warm Stone Sheet** from [04-tenant-portal-stone/design.md](../../design/screens/pages/04-tenant-portal-stone/design.md), [tenant-portal-inspiration.jpg](../../design/references/tenant-portal-inspiration.jpg), and [tenant-portal-inspiration-overview.jpg](../../design/references/tenant-portal-inspiration-overview.jpg).

## Product goals

- [Separate sign-in and administration apps](../../GOAL.md#separate-apps)
- [First-time setup](../../GOAL.md#first-time-setup)
- [Manage tenants and roles](../../GOAL.md#tenant-and-role-management)
- [Invite members](../../GOAL.md#company-invitations)
- [Choose a sign-in method](../../GOAL.md#sign-in-methods)
- [Use permitted tenant apps](../../GOAL.md#tenant-member-access)

## Owner outcome

As the platform owner, I want one shared Rust UI crate to serve all three authentication service surfaces.
I want each surface to enforce its design direction, policy defaults, and secret isolation rules with no duplicated HTML templates.
As a `SuperAdmin`, I want one administration portal to control platform ownership, tenants, members, sign-in policies, registration ceilings, vaults, audit logs, and alerts.
As a `DelegatedAdmin`, I want a scoped portal that shows only assigned tenants, hides platform controls, and shows tenant vaults only when granted vault scope.
As a `TenantOwner` or tenant `Administrator`, I want to manage members, allowed sign-in methods, and registration posture without a vault browser.

## Start

The authentication backend implements ownership, tenant roles, invitations, delegated administration, and tenant application sign-in.
Stories [00-platform-ownership](../00-platform-ownership/STORY.md), [02-company-access](../02-company-access/STORY.md), and [03-company-application-sign-in](../03-company-application-sign-in/STORY.md) define those backend rules.
The `backends/foundation_auth_ui` crate currently exports only request and response wire types in `src/types.rs`.

## Behaviours

| ID | Behaviour | Feature |
| --- | --- | --- |
| B1 | Hosted Sign-In displays `Passkeys` only by default and hides public registration under `invite_only`. | [Hosted Sign-In UI](features/00-hosted-sign-in-ui.md) |
| B2 | Hosted Sign-In renders only sign-in methods enabled for the requesting tenant and shows registration when the tenant enables `open`. | [Hosted Sign-In UI](features/00-hosted-sign-in-ui.md) |
| B3 | Platform owner setup (`/setup?email=...`) accepts only the setup secret and supports resending the setup email. | [Hosted Sign-In UI](features/00-hosted-sign-in-ui.md) |
| B4 | Invited member activation (`/invite?token=...`) always works under both `invite_only` and `open` registration. | [Hosted Sign-In UI](features/00-hosted-sign-in-ui.md) |
| B5 | Embedded frame mode (`/login?embed=1&tenant=...`) renders cleanly with the configured `frame-ancestors` policy for `tenantapp-two`. | [Hosted Sign-In UI](features/00-hosted-sign-in-ui.md) |
| B6 | `SuperAdmin` sees the full platform console with two-panel `Security`, all vaults, and zero debug tabs. | [Auth Service Admin Portal UI](features/01-auth-admin-portal-ui.md) |
| B7 | `SuperAdmin` `Security` Panel 1 configures Platform Admin sign-in methods through a write-only modal backed by Platform Vault. | [Auth Service Admin Portal UI](features/01-auth-admin-portal-ui.md) |
| B8 | `SuperAdmin` `Security` Panel 2 toggles allowed methods and optional `open` registration permission for tenants without social credentials. | [Auth Service Admin Portal UI](features/01-auth-admin-portal-ui.md) |
| B9 | `SuperAdmin` `Vault` inspects Platform Vault and every Tenant Vault with metadata and masked values only. | [Auth Service Admin Portal UI](features/01-auth-admin-portal-ui.md) |
| B10 | `DelegatedAdmin` sees assigned tenants only and sees `Vault` only for assigned tenants when granted vault-access scope. | [Auth Service Admin Portal UI](features/01-auth-admin-portal-ui.md) |
| B11 | `TenantOwner` or tenant `Administrator` operates the eight-page Warm Stone Sheet Tenant Portal with no `Vault` browsing page. | [Tenant Portal UI](features/02-tenant-portal-ui.md) |
| B12 | Tenant `Sign-In Methods` keeps `Passkeys` always on, hides disallowed methods, and exposes `open` registration only when allowed. | [Tenant Portal UI](features/02-tenant-portal-ui.md) |
| B13 | Enabling an allowed social provider opens the write-only Provider Setup Modal and saves credentials to the backend tenant vault. | [Tenant Portal UI](features/02-tenant-portal-ui.md) |
| B14 | `TenantOwner`, tenant `Administrator`, and `OrdinaryMember` cannot view or browse any `Vault` page or foreign vault data. | [Tenant Portal UI](features/02-tenant-portal-ui.md) |
| B15 | Tenant `Members` lists members and invites new company members through the `+ Invite member` modal. | [Tenant Portal UI](features/02-tenant-portal-ui.md) |

## Examples

### Example: Sign in with default instance posture

A visitor opens the hosted sign-in page for a tenant that keeps default settings.
The page offers `Passkeys` only and shows an invite-only footer note with no public registration button.

#### Narratives

1. A visitor opens the hosted sign-in page.
2. The page checks the effective tenant sign-in and registration policy.
3. Only `Passkeys` is active and registration is `invite_only`, so the page hides the method selector grid.
4. No public registration control appears on the page.

#### Activities

- Render default posture: show the passkey CTA and invite-only note.
- Omit disabled methods: hide `Password`, email methods, and social buttons.

### Example: Delegate tenant registration policy

The `SuperAdmin` opens `Security` Panel 2 and allows tenants to opt into `open` public registration.
Northwind Labs keeps `invite_only` by default until its `TenantOwner` enables `open` in the Tenant Portal.
Visitors opening Northwind Labs sign-in then see the registration option, while `/invite?token=...` keeps working for every tenant.

#### Narratives

1. The `SuperAdmin` toggles tenant `open` registration permission on in Panel 2.
2. The `TenantOwner` opens `Sign-In Methods` or `Settings` and switches Northwind Labs from `invite_only` to `open`.
3. Visitors see the public registration option on the hosted sign-in screen for Northwind Labs.
4. Other tenants remain `invite_only` until their own administrators change the setting.

#### Activities

- Control allowance centrally: `SuperAdmin` Panel 2 enables or disables the tenant `open` registration option.
- Decide per tenant: each tenant picks `invite_only` or `open` when allowed.

### Example: Restrict Vault browsing by operator role

The `SuperAdmin` opens `Vault` and inspects `Platform Vault` and all tenant vaults with masked values.
A `DelegatedAdmin` with vault-access scope opens `Vault` and sees only assigned tenant vaults.
A `TenantOwner` opens the Tenant Portal and configures Google through the write-only Provider Setup Modal with zero `Vault` browsing page.

#### Narratives

1. `SuperAdmin` views `Platform Vault` and every tenant vault.
2. A `DelegatedAdmin` with vault scope views only assigned tenant vaults and never `Platform Vault`.
3. A `TenantOwner` configures Google write-only inside `Sign-In Methods` without browsing vault rows.

#### Activities

- Restrict vault browsing: show `Vault` only to `SuperAdmin` and vault-scoped `DelegatedAdmin` operators.
- Keep tenant configuration simple: use the write-only Provider Setup Modal on `Sign-In Methods`.

## Entities and aggregates

| Entity | Meaning |
| --- | --- |
| Hosted Sign-In UI | Standalone authentication surface serving `/login`, `/setup`, `/invite`, and `/login?embed=1&tenant=...`. |
| Auth Service Admin Portal UI | Dual-role administrative surface serving `SuperAdmin` and `DelegatedAdmin` views. |
| Tenant Portal UI | Eight-page Warm Stone Sheet workspace serving a `TenantOwner` or tenant `Administrator` without a `Vault` browser. |
| Sign-In Policy Ceiling | The sign-in methods and optional `open` registration allowance that `SuperAdmin` permits tenants to enable. |
| Tenant Registration Policy | A tenant choice between `invite_only` (default) and `open` public registration when the ceiling allows it. |
| Provider Setup Modal | Write-only credential dialog with redirect URI, client ID, masked client secret, and requested scopes. |
| Vault Access Scope | Permission that lets a `DelegatedAdmin` view `Vault` rows strictly for assigned tenants. |
| Platform Vault | Secret store owned by the platform instance and visible only to `SuperAdmin`. |
| Tenant Vault | Isolated secret store owned by one tenant; visible only to `SuperAdmin` and vault-scoped `DelegatedAdmin` operators. |
| Thin Worker Shell | A zero-template Cloudflare Worker that serves assets and proxies API calls to `auth-core`. |

## End

All three authentication service UI surfaces render from `backends/foundation_auth_ui` on `foundation_ui`.
The three Cloudflare Worker shells mount the shared crate with zero duplicated HTML templates.
Every surface passes live browser verification against its design reference and backend harness.

## Authority and boundaries

- `foundation_auth_ui` owns only the three authentication service UI surfaces.
- `tenantapp-one` and `tenantapp-two` keep separate designs outside `foundation_auth_ui` and are built with `foundation_ui` and `ewe_ui`.
- Thin Worker shells hold no database bindings, no duplicated UI templates, and no raw secret values.
- `Passkeys` stays locked on across Hosted Sign-In, Admin Portal, and Tenant Portal.
- Registration defaults to `invite_only` everywhere; `SuperAdmin` Panel 2 controls whether tenants may opt into `open` public registration.
- Invited member activation (`/invite?token=...`) always works under both `invite_only` and `open` registration.
- Raw secret values never return to the browser after write-only save.
- Direct `Vault` browsing is visible only to `SuperAdmin` (all vaults) and `DelegatedAdmin` (assigned tenants only, when granted vault-access scope).
- `TenantOwner`, tenant `Administrator`, and `OrdinaryMember` never see a `Vault` browsing page or inspect vault items.
- `DelegatedAdmin` never views `Platform Ownership`, global sign-in policy, `Platform Vault`, or unassigned tenants.

## Features and design assets

| Feature | Surface | Design documents and references | Technical plan |
| --- | --- | --- | --- |
| [00 — Hosted Sign-In UI](features/00-hosted-sign-in-ui.md) | `web-ui` | [design.md](../../design/screens/pages/01-signin-app/design.md) · [prototype.html](../../design/screens/pages/01-signin-app/prototype.html) · [auth-split-reference.jpg](../../design/references/auth-split-reference.jpg) | [core.md](plans/technicals/00-hosted-sign-in-ui/core.md) |
| [01 — Auth Service Admin Portal UI](features/01-auth-admin-portal-ui.md) | `admin-ui` | [02-superadmin-portal/design.md](../../design/screens/pages/02-superadmin-portal/design.md) · [prototype.html](../../design/screens/pages/02-superadmin-portal/prototype.html) · [03-delegated-admin-portal/design.md](../../design/screens/pages/03-delegated-admin-portal/design.md) · [prototype.html](../../design/screens/pages/03-delegated-admin-portal/prototype.html) · [admin-dashboard-reference.jpg](../../design/references/admin-dashboard-reference.jpg) | [core.md](plans/technicals/01-auth-admin-portal-ui/core.md) |
| [02 — Tenant Portal UI](features/02-tenant-portal-ui.md) | `tenant-portal` | [04-tenant-portal-stone/design.md](../../design/screens/pages/04-tenant-portal-stone/design.md) · [prototype.html](../../design/screens/pages/04-tenant-portal-stone/prototype.html) · [tenant-portal-inspiration.jpg](../../design/references/tenant-portal-inspiration.jpg) · [tenant-portal-inspiration-overview.jpg](../../design/references/tenant-portal-inspiration-overview.jpg) | [core.md](plans/technicals/02-tenant-portal-ui/core.md) |
