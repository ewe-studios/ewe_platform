# Tenant Portal — Warm Stone Sheet

This design option captures the visual calm and structure of the owner reference images [tenant-portal-inspiration.jpg](../../../references/tenant-portal-inspiration.jpg) and [tenant-portal-inspiration-overview.jpg](../../../references/tenant-portal-inspiration-overview.jpg).

![Tenant Portal List Reference](../../../references/tenant-portal-inspiration.jpg)
![Tenant Portal Overview Reference](../../../references/tenant-portal-inspiration-overview.jpg)

## Glossary

- **Key Performance Indicator (KPI):** A summary metric displayed at the top of a workspace sheet.
- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **Scalable Vector Graphics (SVG):** Inline vector icons drawn with no external file requests.
- **Web Authentication (WebAuthn):** The browser standard for device passkeys.

## Visual Tokens

- **Outer shell and sidebar:** Warm alabaster stone (`#F9F7F4`) with soft hairline border (`#EAE6E0`).
- **Inset white sheet:** Pure white (`#FFFFFF`), `16px` corner radius, and `1px solid #EAE6E0` border with generous breathing room.
- **Primary ink and buttons:** Espresso charcoal (`#1C1917`) with `#231F1D` button fill and `#3B2F2A` brand square.
- **Typography weights:** Calm regular (`400`) and medium (`500`) weights only (`18px` `500` sheet header, `32px` `500` KPI numerals, `15px` `500` brand title, `14px` `400` switcher and body).
- **Header setup:** Sidebar and inset white sheet align on the same top plane. Each sheet starts with one calm single-row header with zero subtitle clutter and zero Overview header buttons.
- **Secondary ink:** Warm stone `#57534E` and `#6E6862` maintaining `>= 4.5:1` contrast against `#FFFFFF` and `#F9F7F4`.
- **Active navigation pill:** Warm stone fill (`#EFECE7`) with zero harsh borders.
- **Filter pills:** Active pill uses `#FFFFFF` with `1px solid #DCD7CF`. Inactive pills use `#F5F2ED` with no border.
- **Notification dot:** Small `#DC2626` dot on the sidebar header bell icon.

## Shell and Navigation Anatomy

- **Sidebar (`256px`, `#F9F7F4`):** Warm alabaster rail with a flush `3.5px` espresso left-edge pill indicator beside the `#EFECE7` active row.
- **Sidebar header:** Espresso square brand mark, tenant name (`Northwind Labs`), search toggle icon, and alerts bell icon with `#E11D48` dot.
- **Workspace switcher pill:** Full-width white rounded pill (`11px` radius, `1px solid #E5E0D8`) with subtle shadow showing the active tenant context.
- **Quick navigation:** `Overview` and `Alerts` (spacious `40px` rows with zero noisy badges).
- **Workspace group:** Title-case `Workspace` section label over `Applications`, `Members`, collapsible `Security` parent with curved L-connector sub-items (`Sign-In Methods`, `Access Rules`, `Vault`), `Audit Log`, and `Settings`.

## Functional Pages

- **Overview:** Opens on `Good morning, Marcus` with inline muted `Jan 2, 2027`, two KPI cards (`34` Active Members with green upward trend, `98.4%` Passkey Adoption with red downward trend), and `Sign-In Performance` (three metrics separated by vertical `#EDE9E3` hairlines above a soft emerald gradient bar chart with dashed baseline and green trend line).
- **Members:** Count pill header, espresso `+ Invite member` modal trigger, KPI row, soft pill filters (`All Members`, `Active`, `Pending`, `Admin`), and two-line rows with revoke actions.
- **Sign-In Methods:** Displays only methods allowed by the `SuperAdmin` policy ceiling. `Passkeys (WebAuthn)` stays locked `Always on`. `Google OAuth` opens the tenant **Provider Setup Modal** and saves credentials write-only into `Northwind Labs Vault`.
- **Applications:** Lists `tenantapp-one` and `tenantapp-two` with flow types and user counts.
- **Access Rules:** Lists enforced tenant rules (`Require passkeys for administrators`, `Invite-only workspace registration`, `Isolate tokens`).
- **Vault:** Strictly isolated to `Northwind Labs Vault`. Hides the Platform Vault and other tenant vaults. Includes `+ Add secret`, `Rotate`, `Delete`, and live two-way sync with `Google OAuth`.
- **Alerts:** Displays pending invitations and configuration notices with acknowledge controls.
- **Settings:** Summarizes workspace name, slug, owner, invite-only registration posture, and vault identifier.

## Craft and Accessibility Rules

- All readable text meets `>= 4.5:1` contrast.
- Zero emoji characters, zero external fonts or Content Delivery Network (CDN) links, and zero uppercase eyebrow kickers appear.
- Interactive controls use `2px` `#231F1D` focus-visible outlines with `2px` offset.

## Direction contract

- **THESIS.** Warm Stone Sheet treats tenant administration as a calm paper ledger on alabaster stone. It refuses dense admin grids, harsh drop shadows, and platform chrome.
- **OWN-WORLD.** Alabaster shell `#F9F7F4` frames a `16px`-rounded white sheet `#FFFFFF` with `1px solid #EAE6E0` borders. A `256px` left rail pairs `#EFECE7` active pills, `3.5px` `#231F1D` edge bars, curved L-connectors, and `#231F1D` espresso buttons.
- **STORY.** A tenant owner reads team membership, passkey adoption, and security posture immediately. The owner trusts that tenant secrets stay isolated inside `Northwind Labs Vault`. The owner invites members, switches allowed sign-in methods, and manages tenant credentials.
- **FIRST VIEWPORT.** The `256px` sidebar and inset white sheet align flush on the top plane. The `Overview` sheet displays `Good morning, Marcus`, `Jan 2, 2027`, two KPI cards (`34` and `98.4%`), and the `Sign-In Performance` chart. Workspace navigation sits in the left rail while `+ Invite member` leads the `Members` sheet.
- **FORM.** **Warm Stone Sheet** is an owner-inspired form pinned from [tenant-portal-inspiration.jpg](../../../references/tenant-portal-inspiration.jpg) and [tenant-portal-inspiration-overview.jpg](../../../references/tenant-portal-inspiration-overview.jpg). It supersedes the Surface A roll (`surface-operate-r0-50e42fec1200`), where Saffron Stamp Ledger leads at index 3 of 7.
- **FINISH.** Unreviewed and undocumented work stays unfinished. The build ends only with the finish review, a passing verdict, `DESIGN.md`, and provenance for every shipping raster.

## Interactive Prototype

Open [prototype.html](./prototype.html) directly in any browser with no network connection required.
