# Auth Service Admin App — `SuperAdmin` View

## Purpose and Boundary

This dedicated administrative application serves the single `SuperAdmin` platform owner.
It is separate from the hosted sign-in application (`web-ui`), the `DelegatedAdmin` view, and the Tenant Portal.
It inherits **Quiet Precision Paper** from [DESIGN.md](../../../core/DESIGN.md) and [admin-dashboard-reference.jpg](../../../references/admin-dashboard-reference.jpg).
Developer debug forms, raw policy editors, inactive account fields, and captured inbox proof forms are excluded.

## Glossary

- **Call to Action (CTA):** The primary button that creates a resource or starts an action.
- **Cloudflare D1 database (D1):** The relational database that stores tenants, users, and audit logs.
- **JSON Web Key Set (JWKS):** The public key document that lets client apps verify signed tokens.
- **Key Performance Indicator (KPI):** A summary metric card shown on the overview page.
- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **Scalable Vector Graphics (SVG):** Vector icons rendered inline with no external file requests.

## Shell Architecture

- **Sidebar (`228px` fixed, `#FFFFFF`, `1px solid #ECEEF2` right border):**
  1. `Overview`
  2. `Platform Ownership`
  3. `Tenants`
  4. `Members`
  5. `Security`
  6. `Vault`
  7. `Audit Log`
  8. `Alerts` (tabular unread count pill)
- **Top Bar (`64px`, `#FFFFFF`, `1px solid #ECEEF2` bottom border):**
  - Left: global search field (`36px` height, `8px` radius, `1px solid #E5E7EB`).
  - Right: D1 health pill, Alerts bell button, owner avatar, role label (`SuperAdmin`), and `Sign out`.
- **Workspace Canvas (`#F7F8FA`, `24px` padding):** Flat `#FFFFFF` cards with `1px solid #ECEEF2` borders and zero resting shadows.

## Primary Views

### Overview
- Four-column KPI strip with `36px` colored icon tiles (amber, indigo, coral, green) and tabular numerals.
- Diagonal-hatch teal bar chart showing synthetic 12-month sign-in volume.
- Dynamic method share card reflecting enabled instance methods (defaults to `100% Passkeys` while optional methods start off).
- Recent Tenants table with search, status filter, and `#0F766E` teal `+ Create tenant` button.

### Platform Ownership
- Shows the sole immutable `SuperAdmin` email, lock status, and instance identifier.
- Never prints or pre-fills setup secrets.
- Provides a guarded inline transfer request form requiring confirmation of the current owner email.

### Tenants
- Searchable table of tenants, owners, member counts, enabled sign-in method counts, connected apps, and status pills.
- Teal `+ Create tenant` button opens a slide-over drawer (name, slug, initial `TenantOwner` email).

### Members
- Lists platform administrators and `DelegatedAdmin` accounts with role badges, delegated scopes, and status pills.
- Teal `+ Invite member` button opens a slide-over drawer with email, role selector, assigned tenant checkboxes, and permission checkboxes including `Manage assigned tenant vaults`.
- Includes a `Pending invitations` tab with resend and revoke actions.

### Security
- The screen contains two separate sign-in policy panels:
  1. **Platform Admin Sign-In:** Controls how `SuperAdmin` and `DelegatedAdmin` sign in. `Passkeys (WebAuthn)` stays locked `Always on`. All six optional methods start `OFF`. Social rows (`Google`, `Facebook`, `X`) provide `Configure` or `Edit credentials`, opening the **Provider Credential Setup Modal** and saving only the `Client Secret` write-only into the **Platform Vault** (`Client ID` stays visible config metadata).
  2. **Allowed Methods for Tenants:** Pure policy toggles controlling which methods and registration modes tenants can see and enable. `Passkeys (WebAuthn)` stays locked `Always on`. All six optional methods start `OFF` (`Hidden from tenants`). This panel also includes the `Allow tenants to enable open public registration` toggle (off by default; default stays `Invite only`). This panel has zero credential inputs or `Configure` buttons.
- Turning on an unconfigured social provider in **Platform Admin Sign-In** opens the **Provider Credential Setup Modal** automatically.
- The modal shows one setup sentence, a read-only Authorized Redirect URI with `Copy`, a Client ID field, a masked write-only Client Secret field, and read-only Requested Scopes.
- The modal notes that `Client Secret` is stored write-only in `foundation_secrets` and never returns to the browser after save.
- When configured, the secret field shows `Configured (write-only)` with placeholder `Enter new secret to rotate` and enables `Remove credentials`.
- Selecting `Save & enable` validates inputs, clears the secret input immediately, marks the provider configured, updates `SOCIAL_<PROVIDER>_CLIENT_SECRET` in **Platform Vault**, and enables the toggle.
- **OIDC Discovery and JWKS** card provides one-click copy buttons for issuer, discovery URL, and JWKS endpoint.

### Vault
- Only `SuperAdmin` can view all vaults from this screen.
- Vault tabs switch between `Platform Vault` and each tenant vault.
- Each row lists key name, category pill, masked value (`••••••••`), last updated UTC timestamp, status pill, `Rotate`, and `Delete`.
- Raw secret values are write-only and never display in plaintext.
- Teal `+ Add secret` button opens a write-only modal targeting the selected vault.
- Saving or removing social credentials in `Security` updates the `Platform Vault` rows automatically.
- Deleting a social provider secret in `Platform Vault` marks that provider unconfigured and disabled in `Security`.

### Audit Log
- Searchable chronological log with event action, actor email, scope, target, outcome pill, and tabular Coordinated Universal Time (UTC) timestamps.

### Alerts
- Lists platform operational and security notices with severity pills, unread count sync, and acknowledge actions.

## Craft and Accessibility Rules

- Primary workspace actions use `#0F766E` teal (`#115E59` hover).
- Cards never nest bordered cards inside other bordered cards.
- Zero emoji characters and zero uppercase eyebrow kickers appear anywhere.
- Readable text maintains `>= 4.5:1` contrast using `#111827`, `#374151`, `#4B5563`, and `#525B6B`.

## Interactive Prototype

Open [prototype.html](./prototype.html) directly in any browser with no network connection required.
