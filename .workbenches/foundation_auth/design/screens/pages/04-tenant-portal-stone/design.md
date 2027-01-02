---
name: Warm Stone Sheet
description: Calm alabaster-stone tenant portal wrapping an inset pure-white rounded sheet.
colors:
  stone-bg: "#F9F7F4"
  stone-pill: "#F5F2ED"
  stone-active: "#EFECE7"
  stone-badge: "#F2EFEA"
  stone-line: "#EAE6E0"
  stone-line-ctrl: "#E5E0D8"
  stone-line-pill: "#DCD7CF"
  stone-divider: "#EDE9E3"
  stone-row: "#F0ECE6"
  stone-card-border: "#E8E4DE"
  stone-switch-off: "#D6D0C6"
  sheet: "#FFFFFF"
  espresso: "#1C1917"
  espresso-btn: "#231F1D"
  espresso-hover: "#3B2F2A"
  ink-sub: "#57534E"
  ink-muted: "#6E6862"
  dot-coral: "#E11D48"
  trend-up: "#15803D"
  ok-bg: "#ECFDF5"
  ok-fg: "#166534"
  warn-bg: "#FEF3C7"
  warn-fg: "#92400E"
  danger-bg: "#FEF2F2"
  danger-fg: "#B91C1C"
  danger-border: "#FECACA"
typography:
  kpi:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "32px"
    fontWeight: 500
    lineHeight: 1.1
    letterSpacing: "-0.02em"
  metric:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "24px"
    fontWeight: 500
    lineHeight: 1.15
    letterSpacing: "-0.02em"
  sheet-title:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "18px"
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: "-0.015em"
  sheet-date:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: 1.35
    letterSpacing: "0em"
  brand:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "15px"
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: "-0.015em"
  nav:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "14.5px"
    fontWeight: 400
    lineHeight: 1.4
    letterSpacing: "0em"
  body:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.5
    letterSpacing: "0em"
  control:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "13.5px"
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: "0em"
  label:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.35
    letterSpacing: "0em"
  meta:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "12.5px"
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: "0em"
  pill:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "12px"
    fontWeight: 500
    lineHeight: 1.25
    letterSpacing: "0em"
rounded:
  edge-bar: "3px"
  check: "5px"
  brand: "8px"
  menu-btn: "9px"
  control: "10px"
  switcher: "11px"
  card: "14px"
  sheet: "16px"
  pill: "9999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "22px"
  xxl: "28px"
components:
  button-primary:
    backgroundColor: "{colors.espresso-btn}"
    textColor: "{colors.sheet}"
    rounded: "{rounded.pill}"
    padding: "0 15px"
    height: "36px"
  button-primary-hover:
    backgroundColor: "{colors.espresso-hover}"
    textColor: "{colors.sheet}"
  button-secondary:
    backgroundColor: "{colors.sheet}"
    textColor: "{colors.espresso}"
    rounded: "{rounded.pill}"
    padding: "0 12px"
    height: "34px"
  switcher-pill:
    backgroundColor: "{colors.sheet}"
    textColor: "{colors.espresso}"
    rounded: "{rounded.switcher}"
    padding: "0 13px"
    height: "40px"
  inset-sheet:
    backgroundColor: "{colors.sheet}"
    textColor: "{colors.espresso}"
    rounded: "{rounded.sheet}"
    padding: "26px 30px"
  kpi-card:
    backgroundColor: "{colors.sheet}"
    textColor: "{colors.espresso}"
    rounded: "{rounded.card}"
    padding: "22px 24px"
  nav-item-active:
    backgroundColor: "{colors.stone-active}"
    textColor: "{colors.espresso}"
    rounded: "{rounded.control}"
    padding: "0 12px"
    height: "40px"
---

# Tenant Portal — Warm Stone Sheet

This design option captures the visual calm and structure of the owner reference images [tenant-portal-inspiration.jpg](../../../references/tenant-portal-inspiration.jpg) and [tenant-portal-inspiration-overview.jpg](../../../references/tenant-portal-inspiration-overview.jpg).

![Tenant Portal List Reference](../../../references/tenant-portal-inspiration.jpg)
![Tenant Portal Overview Reference](../../../references/tenant-portal-inspiration-overview.jpg)

## Glossary

- **Key Performance Indicator (KPI):** A summary metric displayed at the top of a workspace sheet.
- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **Scalable Vector Graphics (SVG):** Inline vector icons drawn with no external file requests.
- **Web Authentication (WebAuthn):** The browser standard for device passkeys.

## Overview

Warm Stone Sheet pairs a warm alabaster sidebar with an inset pure-white rounded workspace sheet.
Every view uses calm regular (`400`) and medium (`500`) weights with generous hairline-separated spacing.
Derived code tokens live in [warm-stone-sheet.tokens.css](../../../core/generated/warm-stone-sheet.tokens.css) and [warm-stone-sheet.tokens.json](../../../core/generated/warm-stone-sheet.tokens.json).

## Visual Tokens

- **Outer shell and sidebar:** Warm alabaster stone (`#F9F7F4`) with soft hairline border (`#EAE6E0`).
- **Inset white sheet:** Pure white (`#FFFFFF`), `16px` corner radius, and `1px solid #EAE6E0` border with generous breathing room.
- **Primary ink and buttons:** Espresso charcoal (`#1C1917`) with `#231F1D` button fill and `#3B2F2A` brand square.
- **Typography weights:** Calm regular (`400`) and medium (`500`) weights only (`18px` `500` sheet header, `32px` `500` KPI numerals, `15px` `500` brand title, `14px` `400` switcher and body).
- **Header setup:** Sidebar and inset white sheet align on the same top plane. Each sheet starts with one calm single-row header with zero subtitle clutter and zero Overview header buttons.
- **Secondary ink:** Warm stone `#57534E` and `#6E6862` maintaining `>= 4.5:1` contrast against `#FFFFFF` and `#F9F7F4`.
- **Active navigation pill:** Warm stone fill (`#EFECE7`) with zero harsh borders.
- **Filter pills:** Active pill uses `#FFFFFF` with `1px solid #DCD7CF`. Inactive pills use `#F5F2ED` with no border.
- **Notification dot:** Small `#E11D48` dot on the sidebar header bell icon.

## Shell and Navigation Anatomy

- **Sidebar (`256px`, `#F9F7F4`):** Warm alabaster rail with a flush `3.5px` espresso left-edge pill indicator beside the `#EFECE7` active row.
- **Sidebar header:** Espresso square brand mark, tenant name (`Northwind Labs`), search toggle icon, and alerts bell icon with `#E11D48` dot.
- **Workspace switcher pill:** Full-width white rounded pill (`11px` radius, `1px solid #E5E0D8`) with subtle shadow showing the active tenant context.
- **Quick navigation:** `Overview` and `Alerts` (spacious `40px` rows with zero noisy badges).
- **Workspace group:** Title-case `Workspace` section label over `Applications`, `Members`, collapsible `Security` parent with curved L-connector sub-items (`Sign-In Methods`, `Access Rules`), `Audit Log`, and `Settings`.

## Functional Pages

- **Overview:** Opens on `Good morning, Marcus` with inline muted `Jan 2, 2027`, two KPI cards (`34` Active Members with green upward trend, `98.4%` Passkey Adoption with red downward trend), and `Sign-In Performance` (three metrics separated by vertical `#EDE9E3` hairlines above a soft emerald gradient bar chart with dashed baseline and green trend line).
- **Members:** Count pill header, espresso `+ Invite member` modal trigger, KPI row, soft pill filters (`All Members`, `Active`, `Pending`, `Admin`), and two-line rows with revoke actions.
- **Sign-In Methods:** Displays only methods allowed by the `SuperAdmin` policy ceiling. `Passkeys (WebAuthn)` stays locked `Always on`. Social providers (`Google OAuth`, `Facebook Login`, `X (OAuth 2.0)`) open the tenant **Provider Setup Modal** with provider-specific instructions and save only the `Client Secret` write-only to backend vault storage. No `Vault` browsing page appears in the Tenant Portal.
- **Applications:** Lists `tenantapp-one` and `tenantapp-two` with flow types and user counts.
- **Access Rules:** Lists enforced tenant rules (`Require passkeys for administrators`, `Invite-only workspace registration`, `Isolate tokens`).
- **Audit Log:** Displays tenant audit events in chronological order with outcome pills.
- **Alerts:** Displays pending invitations and configuration notices with acknowledge controls.
- **Settings:** Summarizes workspace name, slug, owner, and invite-only registration posture. When `SuperAdmin` permits open public registration, an interactive `Registration policy` toggle switches between `Invite only` (default) and `Open public registration`.

## Craft and Accessibility Rules

- All readable text meets `>= 4.5:1` contrast.
- Zero emoji characters, zero external fonts or Content Delivery Network (CDN) links, and zero uppercase eyebrow kickers appear.
- Interactive controls use `2px` `#1C1917` focus-visible outlines with `2px` offset.
- Modals and dropdown menus close on `Escape` and outside click, and return focus to the opener.

## Direction contract

- **THESIS.** Warm Stone Sheet treats tenant administration as a calm paper ledger on alabaster stone. It refuses dense admin grids, harsh drop shadows, and platform chrome.
- **OWN-WORLD.** Alabaster shell `#F9F7F4` frames a `16px`-rounded white sheet `#FFFFFF` with `1px solid #EAE6E0` borders. A `256px` left rail pairs `#EFECE7` active pills, `3.5px` `#231F1D` edge bars, curved L-connectors, and `#231F1D` espresso buttons.
- **STORY.** A tenant owner reads team membership, passkey adoption, and security posture immediately. The owner trusts that social `Client Secret` values save write-only to backend storage without exposing a `Vault` browsing page. The owner invites members, switches allowed sign-in methods, and configures tenant registration when allowed.
- **FIRST VIEWPORT.** The `256px` sidebar and inset white sheet align flush on the top plane. The `Overview` sheet displays `Good morning, Marcus`, `Jan 2, 2027`, two KPI cards (`34` and `98.4%`), and the `Sign-In Performance` chart. Workspace navigation sits in the left rail while `+ Invite member` leads the `Members` sheet.
- **FORM.** **Warm Stone Sheet** is an owner-inspired form pinned from [tenant-portal-inspiration.jpg](../../../references/tenant-portal-inspiration.jpg) and [tenant-portal-inspiration-overview.jpg](../../../references/tenant-portal-inspiration-overview.jpg). It supersedes the Surface A roll (`surface-operate-r0-50e42fec1200`), where Saffron Stamp Ledger leads at index 3 of 7.
- **FINISH.** Unreviewed and undocumented work stays unfinished. The build ends only with the finish review, a passing verdict, `DESIGN.md`, and provenance for every shipping raster.

## Interactive Prototype

Open [prototype.html](./prototype.html) directly in any browser with no network connection required.
