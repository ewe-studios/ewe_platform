# Auth Service Admin App — `DelegatedAdmin` View

## Purpose and Boundary

This scoped view of the Auth Service administration app serves a `DelegatedAdmin` operator.
It inherits **Quiet Precision Paper** from [DESIGN.md](../../../core/DESIGN.md) and [admin-dashboard-reference.jpg](../../../references/admin-dashboard-reference.jpg).
It hides `Platform Ownership`, global sign-in policy edits, unassigned tenants, and developer debug forms.

## Glossary

- **Call to Action (CTA):** The primary button that starts an action or opens a creation flow.
- **Cloudflare D1 database (D1):** The relational database that stores tenants, users, and audit logs.
- **Key Performance Indicator (KPI):** A summary metric card shown on the overview page.
- **Scalable Vector Graphics (SVG):** Vector icons rendered inline with no external file requests.

## Shell Architecture

- **Sidebar (`228px` fixed, `#FFFFFF`, `1px solid #ECEEF2` right border):**
  1. `Overview`
  2. `My Tenants`
  3. `Members`
  4. `Vault` (assigned tenant vaults only when granted)
  5. `Audit Log`
  6. `Alerts` (tabular unread count pill)
  7. `Access Scope` (read-only permissions summary)
- **Top Bar (`64px`, `#FFFFFF`, `1px solid #ECEEF2` bottom border):**
  - Left: scoped search input (`36px` height, `8px` radius, `1px solid #E5E7EB`).
  - Right: D1 health pill, Alerts bell button, operator avatar, role label (`DelegatedAdmin`), and `Sign out`.
- **Workspace Canvas (`#F7F8FA`, `24px` padding):** Flat `#FFFFFF` cards with `1px solid #ECEEF2` borders and zero resting shadows.

## Primary Views

### Overview
- Four-column scoped KPI strip (`Assigned tenants`, `Members in scope`, `Open invitations`, `Unread alerts`).
- Full-width assigned tenant table with read-only tenant detail drawer showing active methods (`Passkeys` always on).
- Granted permissions live under the `Access Scope` left-navigation page.

### My Tenants
- Displays only the tenants assigned to the signed-in `DelegatedAdmin` (`Northwind Labs`, `Harbor Freight Data`).
- Omits unassigned tenants (`Meridian Cloud`, `Solstice Retail`).
- Selecting `Inspect` opens a read-only drawer listing tenant slug, owner, member count, connected apps, and effective sign-in methods.

### Members
- Shows members and pending invitations belonging strictly to assigned tenants.
- `#0D9488` teal `+ Invite member` button opens a slide-over drawer.
- The tenant selector lists only assigned tenants and allows inviting `Member` or `Admin` (never `SuperAdmin` or `Platform Admin`).

### Vault
- Shows only vaults for assigned tenants (`Northwind Labs`, `Harbor Freight Data`) when `Manage assigned tenant vaults` is granted.
- Never shows the `Platform Vault` or unassigned tenant vaults.
- Displays masked values (`••••••••`) with write-only `+ Add secret`, `Rotate`, and `Delete` actions.

### Audit Log
- Searchable chronological log filtered strictly to assigned tenants.

### Alerts
- Scoped operational notices for assigned tenants with mark-read actions and sidebar badge sync.

### Access Scope
- Read-only matrix showing granted capabilities (`View assigned tenants`, `Invite scoped members`, `Manage assigned tenant vaults`, `Read scoped audit logs`) and restricted platform controls (`Platform Ownership`, `Platform Vault`, `Global Sign-In Policy`, `Unassigned tenants`).

## Craft and Accessibility Rules

- Primary workspace actions use `#0F766E` teal (`#115E59` hover).
- Cards never nest bordered cards inside other bordered cards.
- Zero emoji characters and zero uppercase eyebrow kickers appear anywhere.
- Readable text maintains `>= 4.5:1` contrast using `#111827`, `#374151`, `#4B5563`, and `#525B6B`.

## Interactive Prototype

Open [prototype.html](./prototype.html) directly in any browser with no network connection required.
