# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Platform owners, delegated administrators, tenant owners, tenant administrators, and end users operate `foundation_auth` in standard web browsers.

- **Platform owner (`SuperAdmin`):** Completes first-time setup, proves email control, manages tenants, and controls instance-wide sign-in policy.
- **Delegated administrator (`DelegatedAdmin`):** Manages only assigned tenants, invited members, scoped audit logs, and scoped alerts.
- **Tenant owner and administrator:** Manages one company team, invites members, configures allowed tenant sign-in methods, and inspects connected apps.
- **End user and tenant member:** Accepts an invitation, signs in with an enabled method, and opens authorized tenant applications.

## Product Purpose

`foundation_auth` provides shared web authentication and multi-tenant access management on Cloudflare Workers and the Cloudflare D1 database (D1).
The service gives multiple applications one OpenID Connect (OIDC) Identity Provider (IdP) instead of separate login codebases.
Success means users sign in with Passkeys by default while administrators enforce strict platform, tenant, and application boundaries.

## Positioning

`foundation_auth` separates authentication pages, platform administration, tenant team management, and third-party company applications.
One sole `SuperAdmin` governs each instance inside D1.
Each application keeps its own local authorization rules after OIDC sign-in completes.
Every front-end surface renders with zero external runtime dependencies.

## Separated Applications

- **`web-ui` (Hosted Sign-In App):** Handles `/login`, invitation activation, and first-time `/setup?email=...` completion. Contains zero administrative controls.
- **`admin-ui` (`SuperAdmin` Portal):** Manages platform ownership, tenants, platform administrators, instance-wide sign-in policy, tenant policy ceiling, all vaults, audit logs, and alerts.
- **`admin-ui` (`DelegatedAdmin` Portal):** Provides the same administration shell scoped strictly to assigned tenants, granted permissions, and assigned tenant vaults when granted.
- **`tenant-portal` (Tenant Portal):** Dedicated company-team workspace covering `Overview`, `Members`, `Sign-In Methods`, `Applications`, `Access Rules`, `Audit Log`, `Alerts`, and `Settings`. It contains no `Vault` browsing page.
- **`tenantapp-one`:** Third-party company app using full-page OIDC redirect sign-in, its own product workspace, and its own local authorization admin panel.
- **`tenantapp-two`:** Third-party company app using embedded sign-in tabs (`Inline Component`, `Hosted Popup`, `Sandboxed Iframe`), its own product workspace, and its own local authorization admin panel.

## Sign-In and Registration Policy

- **Seven supported methods:** `Passkeys` (Web Authentication, WebAuthn), `Password`, `Email Magic Link`, `Email 6-Digit Code`, `Google`, `Facebook`, and `X`.
- **Passkeys always-on default:** `Passkeys` stays enabled on every instance and every tenant. Administrators cannot disable it.
- **Optional methods start OFF:** All six optional methods (`Password`, `Email Magic Link`, `Email 6-Digit Code`, `Google`, `Facebook`, `X`) start disabled until the `SuperAdmin` enables them.
- **Tenant ceiling rule:** A tenant can enable or disable an optional method only when the instance enables that method.
- **Invite-only registration default:** Public registration is disabled by default. The hosted sign-in page shows no public sign-up button. Administrators and tenant owners invite users from `Members` using `+ Invite member`.
- **Vault visibility boundary:** `SuperAdmin` views the `Platform Vault` and all tenant vaults. A vault-scoped `DelegatedAdmin` views assigned tenant vaults only, never the `Platform Vault` and never unassigned tenant vaults. Tenant roles (`TenantOwner`, tenant `Admin`) and ordinary members never see a `Vault` browsing page; they submit social OAuth secrets write-only through the `Sign-In Methods` provider setup modal.
- **Social client secret storage:** `Client ID` stays visible provider configuration metadata. Only `Client Secret` (`SOCIAL_<PROVIDER>_CLIENT_SECRET`) is stored write-only inside `foundation_secrets` and never returns to the browser.

## Capabilities and Constraints

- **Method isolation:** Each sign-in method runs its own validation path so password rules never block passkey or email-only flows.
- **Multi-tenant data isolation:** D1 stores tenants, roles, invitations, sessions, and audit logs with strict tenant boundaries.
- **Self-contained front-end assets:** Pages render HyperText Markup Language (HTML), Cascading Style Sheets (CSS), and JavaScript (JS) locally. They embed Scalable Vector Graphics (SVG) icons directly without external asset requests.
- **Cloudflare Workers target:** The server delivers lightweight page responses directly from WebAssembly (Wasm) Workers.

## Brand Commitments

The owner locks visual authority by surface:

- **Auth Service surfaces (`web-ui`, `SuperAdmin`, `DelegatedAdmin`):** Inherit **Quiet Precision Paper** from [DESIGN.md](DESIGN.md), bound to [auth-split-reference.jpg](../references/auth-split-reference.jpg) and [admin-dashboard-reference.jpg](../references/admin-dashboard-reference.jpg).
- **Tenant Portal:** Receives its own distinct accent and team-focused layout through a `concept-seed` decision round.
- **`tenantapp-one` and `tenantapp-two`:** Each receives its own distinct third-party product visual world through a `concept-seed` decision round.

## Evidence on Hand

- [auth-split-reference.jpg](../references/auth-split-reference.jpg): Approved split-screen light-mode reference for `web-ui`.
- [admin-dashboard-reference.jpg](../references/admin-dashboard-reference.jpg): Approved light-mode workspace reference for `SuperAdmin` and `DelegatedAdmin`.
- [decision-round.md](../screens/decision-round.md) and [decision-round.html](../screens/decision-round.html): Surface `concept-seed` decision round for `Tenant Portal`, `tenantapp-one`, and `tenantapp-two`.
- [WORKBENCH.md](../../WORKBENCH.md) and [GOAL.md](../../GOAL.md): Confirmed product stories for ownership, tenant access, and tenant application sign-in.

## Product Principles

1. **Separate intent by application:** Keep sign-in, platform administration, tenant team management, and product apps on dedicated surfaces.
2. **Default to phishing-resistant access:** Keep `Passkeys` always on and require explicit activation for optional methods.
3. **Preserve user context across methods:** Keep the typed email address when a user switches among enabled methods.
4. **Enforce invite-only entry by default:** Guide uninvited visitors to contact their workspace administrator instead of showing public sign-up controls.
5. **Enforce least privilege:** Show only the routes, tenants, and controls that match the signed-in role.

## Accessibility & Inclusion

All web pages target Web Content Accessibility Guidelines AA (WCAG AA) contrast (`4.5:1` minimum for normal text and readable labels).
Every interactive control supports keyboard navigation, visible focus rings, and descriptive Accessible Rich Internet Applications (ARIA) labels.
