# Screen Design: Admin Dashboard (`/dashboard`)

## Visual Reference

![Admin Dashboard Reference](../../../references/admin-dashboard-reference.jpg)

This specification applies [DESIGN.md](../../../core/DESIGN.md) to the `/dashboard` administrative workspace.

## Purpose and Boundary

`/dashboard` serves authenticated platform owners and tenant administrators managing ownership, tenants, members, invitations, captured email, audit records, and security posture.
Before SuperAdmin ownership is established, `GET /dashboard` returns a Hypertext Transfer Protocol (HTTP) `302` redirect to `/setup`.
Once SuperAdmin ownership exists, unauthenticated requests to `GET /dashboard` redirect to `/login`.

## Shell Architecture

- **Left Sidebar (`228px` fixed width, `#FFFFFF`, `1px solid #ECEEF2` right border):**
  - Top brand row (`64px` height): compact brand icon square and `"Foundation Auth"` title (`16px`, weight `700`, `#111827`).
  - Eight primary navigation items (`38px` height, `8px` radius, `1.5px` stroke inline Scalable Vector Graphics (SVG) icons):
    1. `Overview`
    2. `Platform Ownership`
    3. `Tenants`
    4. `Members & Roles`
    5. `Invitations`
    6. `Email Inbox` (hidden by default; renders only for an authenticated SuperAdmin with a right-aligned count pill)
    7. `Audit Log`
    8. `Security`
  - Active item uses `#F3F4F6` fill and `#111827` weight `600` text; inactive items use `#4B5563` text with `#F9FAFB` hover fill.
  - Below `960px`, a header toggle button slides the sidebar over the workspace cleanly.
- **Top Bar (`64px` height, `#FFFFFF`, `1px solid #ECEEF2` bottom border):**
  - Left: workspace search input (`max-width: 340px`, `36px` height, `1px solid #E5E7EB`, `8px` radius, search SVG icon).
  - Right utility group: Cloudflare D1 database (D1) health chip (`#DCFCE7` / `#15803D`), SuperAdmin-only inbox bell button (hidden by default), `32px` avatar, and user email. A `Sign Out` button (`1px solid #E5E7EB`, `8px` radius) sits at far right.

## Main Workspace (`#F7F8FA` Canvas, `24px` Padding)

### Overview Section

- **Header:** Page title `"Overview"` (`20px`, weight `600`, `#111827`) with no eyebrow kicker above it.
- **Four-Column Key Performance Indicator (KPI) Strip (`16px` grid gap):**
  - Flat `#FFFFFF` cards (`1px solid #ECEEF2`, `12px` radius, `20px` padding) with zero resting drop shadows.
  - Each card holds a `36px` colored icon tile (`8px` radius, white `1.5px` stroke SVG icon), `#4B5563` label, `26px` tabular numeral, and status badge:
    1. **Platform Status:** Amber tile (`#F59E0B`), ownership state (`Claimed` or `Open`), SuperAdmin badge.
    2. **Tenants:** Indigo tile (`#6366F1`), total tenant count, active count label.
    3. **Members:** Coral tile (`#F97316`), total member count, active role summary.
    4. **Audit Events:** Green tile (`#65A30D`), total audit count, and a SuperAdmin-only captured email count badge (hidden for other roles).

### Data Tables and Inline Action Panels

- **Card Container:** `#FFFFFF` fill, `1px solid #ECEEF2` border, `12px` radius.
- **Table Toolbar (`16px 20px` padding):**
  - Left: section heading (`16px`, weight `600`, `#111827`).
  - Right: table search (`1px solid #E5E7EB`, `8px` radius) and filter button. Beside them sits a `#0D9488` teal Call to Action (CTA) button (`#0F766E` hover, `#FFFFFF` text, `8px` radius, `+` icon).
- **Table Styling:**
  - Column headers in `12px`–`13px` `#4B5563` weight `500` over `1px solid #ECEEF2` divider.
  - Rows separated by `1px solid #F3F4F6` with `#111827` primary values and `#4B5563` secondary identifiers or emails.
  - Tabular alignment on all counts, timestamps, and pagination buttons.
  - Soft semantic status pills (`9999px` radius): Active (`#DCFCE7` / `#15803D`), Pending (`#FEF3C7` / `#B45309`), Revoked (`#FEE2E2` / `#B91C1C`), Neutral (`#F3F4F6` / `#374151`).
- **Inline Action Panels (No Unnecessary Modals):**
  - Clicking `+ Create Tenant`, `+ Invite Member`, `Claim Ownership`, or a row action opens an inline `#F8F9FB` drawer (`1px solid #ECEEF2`, `10px` radius).
  - Inline panels validate inputs in place with `#DC2626` error messages and update table rows immediately upon completion.

### Workspace Views

- **Platform Ownership:** Displays the established SuperAdmin owner identifier, owner email badge for the SuperAdmin session, closed setup status, and tenant count. Never prints or pre-fills any bootstrap secret value in Hypertext Markup Language (HTML).
- **Tenants:** Lists tenant names, identifiers, owner emails, member counts, status pills, and inline tenant creation or ownership transfer panels.
- **Members & Roles:** Lists members, assigned roles, tenant scope, passkey/Multi-Factor Authentication (MFA) badges, and inline role assignment controls.
- **Invitations:** Lists pending, accepted, and revoked email invitations with inline invite creation and revocation actions.
- **Email Inbox (SuperAdmin Only):** Stays hidden by default across the sidebar navigation item, top bar bell button, badge pills, and outbox panel. The dashboard reveals these controls and fetches `/api/demo/outbox` only when the signed-in session has `is_super_admin === true`. Non-SuperAdmin sessions never request `/api/demo/outbox`. Lists captured emails, delivery status, and one-click token helpers for SuperAdmin inspection.
- **Audit Log:** Displays chronological security events with actor, action, target, timestamp, and outcome pills.
- **Security:** Displays active session policies, Web Authentication (WebAuthn) enforcement, and OpenID Connect (OIDC) client settings.
