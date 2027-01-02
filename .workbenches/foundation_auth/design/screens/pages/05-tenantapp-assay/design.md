# Tenant App One — Skyline Glass Redirect & Workspace

This prototype pairs the luminous sky redirect sign-in reference [tenantapp-one-signin-ref.jpg](../../../references/tenantapp-one-signin-ref.jpg) with the authenticated workflow reference [tenantapp-inspiration.jpg](../../../references/tenantapp-inspiration.jpg).

![TenantApp One Redirect Sign-In Reference](../../../references/tenantapp-one-signin-ref.jpg)
![Tenant App Workspace Reference](../../../references/tenantapp-inspiration.jpg)

## Glossary

- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **Role-Based Access Control (RBAC):** Rules inside an application that map roles to local permissions.
- **Scalable Vector Graphics (SVG):** Inline vector icons drawn with no external file requests.

## Visual Tokens

- **Workspace canvas:** Crisp cool gray (`#F4F6F9`).
- **Cards and sidebar:** Pure white (`#FFFFFF`) with `1px solid #E5E7EB` borders and `16px` card corner radius.
- **Primary dark controls:** Slate charcoal (`#111827`) for the active sidebar tile and active queue filter pill.
- **Primary action accent:** Cobalt blue (`#2563EB`, hover `#1D4ED8`) for checkboxes and the sticky bulk approve button.
- **Status block palette:** Mint (`#86EFAC`) for rule-approved items, cool slate (`#CBD5E1`) for held items, and amber (`#F59E0B`) for issues.

## Collapsible Sidebar Menu

- **Closed mode (default, `68px`):** Compact white rail with dark rounded brand mark, stacked icons with centered labels (`Overview`, `Queue`, `Issues` with badge `3`, `Admin`, `Vault`, bottom `Settings` and `Help`). The active item renders as a solid `#111827` rounded tile.
- **Open mode (`224px`):** Smoothly expands using either the rail chevron toggle or the `Sidebar: Closed | Open` header toggle. Displays brand name, horizontal icon and label rows, section headers, and right-aligned count pills.

## Prototype Modes

A compact top bar lets reviewers inspect all four flows in one file:

1. **Sign-In: Redirect (`tenantapp-one`, default):** Full-bleed luminous sky gradient (`#8ECDF2` to `#F4F9FE`), soft painted SVG horizon clouds, delicate white concentric orbital arcs, top-left obsidian `TenantApp One` emblem, centered frosted-glass card (`26px` radius), floating `52px` door-entry tile, `Northwind Labs · OIDC + PKCE` pill, glossy obsidian `Continue with Foundation Auth` button, dotted divider, and read-only `Passkeys Ready`, `Invite-Only`, and `Isolated Vault` chips. Zero local password inputs and zero public sign-up button.
2. **Workspace (9 distinct rail pages):**
   - `Close`: Month-end period close dashboard (`18`/`22`-segment task bar, `$0.00 variance` card, interactive close checklist).
   - `Queue`: Invoice queue with rich SVG emblems, `48` segmented status blocks, early-pay timeline, live cobalt selection checkboxes, and sticky bulk bar (`Hold [H]`, `Approve N invoices [A]`).
   - `Issues`: Split exception resolution view with left severity list and right PO-vs-invoice variance inspector (`Approve variance`, `Request credit memo`, `Mark duplicate & reject`). Resolving updates the rail badge live.
   - `Audit`: Filterable chronological trail (`All`, `Approvals`, `Exceptions`, `RBAC & Vault`).
   - `Value`: Early-pay discount capture KPIs and vendor capture progress bars.
   - `Admin`: App-local RBAC roles and assigned operators (separate from Foundation Auth).
   - `Vault`: Isolated Worker-scoped `tenantapp-one-vault` `foundation_secrets` table with write-only `+ Add secret`, `Rotate`, and `Delete`.
   - `Settings`: Approval thresholds and read-only OIDC issuer summary.
   - `Help`: Keyboard shortcuts (`H`, `A`, `/`) and operator support guidance.
3. **Local Admin & Vault:** Quick shortcut directly to `Admin` and `Vault`.
4. **Sign-In: Embedded Tabs (`tenantapp-two`):** Live `Inline Component`, `Hosted Popup`, and `Sandboxed Iframe` embedding tabs with `Passkeys` active by default.

## Craft and Accessibility Rules

- All button and body text meets `>= 4.5:1` contrast (including white on `#2563EB` at `5.17:1`).
- Zero emoji characters, zero external fonts or Content Delivery Network (CDN) links, and zero uppercase eyebrow kickers above headings appear.
- Interactive controls use `2px` `#2563EB` focus-visible outlines with `2px` offset.

## Direction contract

- **THESIS.** `tenantapp-one` separates a luminous sky OIDC redirect door from a high-precision invoice workspace. It refuses generic local password boxes, public sign-up buttons, and flat accounting tables.
- **OWN-WORLD.** Redirect entry uses a `#8ECDF2`-to-`#F4F9FE` sky gradient, SVG clouds, orbital arcs, frosted `26px` glass, and a `#14171F` obsidian button. The Assay workspace shifts to `#F4F6F9` gray, `#FFFFFF` `16px` cards, a `68px` or `224px` rail, `#2563EB` cobalt actions, and `48` status blocks.
- **STORY.** A user sees that Foundation Auth governs identity through OIDC, Proof Key for Code Exchange (PKCE), and passkeys. After redirect, the user trusts the `48`-item queue status and local `tenantapp-one-vault` boundary. The user selects eligible invoices, runs bulk approval, or manages local RBAC roles.
- **FIRST VIEWPORT.** On redirect entry, the full-height sky canvas holds the top-left `TenantApp One` emblem and centers the frosted glass card. The card stacks a `52px` door tile, heading, `Northwind Labs · OIDC + PKCE` pill, and obsidian `Continue with Foundation Auth` button. Inside the workspace, the `68px` rail sits left of the `Invoice queue` header, search pill, `48` status blocks, and sticky approval bar.
- **FORM.** **Skyline Glass Redirect** and **Assay Queue Precision** workspace form an owner-inspired direction pinned from [tenantapp-one-signin-ref.jpg](../../../references/tenantapp-one-signin-ref.jpg) and [tenantapp-inspiration.jpg](../../../references/tenantapp-inspiration.jpg). They supersede the Surface B roll (`surface-operate-r0-5a15914471f2`), where Alder Lab Notebook leads at index 4 of 7.
- **FINISH.** Unreviewed and undocumented work stays unfinished. The build ends only with the finish review, a passing verdict, `DESIGN.md`, and provenance for every shipping raster.

## Interactive Prototype

Open [prototype.html](./prototype.html) directly in any browser with no network connection required.
