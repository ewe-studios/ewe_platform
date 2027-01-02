# Foundation Auth Surface Decision Round

Open [decision-round.html](./decision-round.html) in a browser to inspect every visual sample and interact with each option.

## Locked Surface Selections

The owner locks one visual direction for each surface before implementation starts.

| Surface | Application Scope | Locked Direction | Brief |
| --- | --- | --- | --- |
| Auth Service | `web-ui`, `admin-ui` (`SuperAdmin` and `DelegatedAdmin`) | **Quiet Precision Paper** (locked) | [01-signin-app](./pages/01-signin-app/design.md), [02-superadmin-portal](./pages/02-superadmin-portal/design.md), [03-delegated-admin-portal](./pages/03-delegated-admin-portal/design.md) |
| Tenant Portal | `tenant-portal` | **Warm Stone Sheet** (locked) | [04-tenant-portal-stone](./pages/04-tenant-portal-stone/design.md) |
| `tenantapp-one` | OpenID Connect (OIDC) Redirect | **Skyline Glass Redirect** + Assay Queue Precision workspace (locked) | [05-tenantapp-assay](./pages/05-tenantapp-assay/design.md) |
| `tenantapp-two` | Embedded Sign-In | **Versa Obsidian** (locked) | [06-tenantapp-two-embedded](./pages/06-tenantapp-two-embedded/design.md) |

## Glossary

- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **Role-Based Access Control (RBAC):** Rules inside an application that map roles to local actions.
- **Seed reference:** A short hash label that records a deterministic roll without exposing the raw seed key.

## Locked Decisions Applied to Every Surface

- `Passkeys` stay always on and cannot be disabled at the instance or tenant level.
- All six optional methods (`Password`, `Email Magic Link`, `Email 6-Digit Code`, `Google`, `Facebook`, `X`) start off.
- Tenants can toggle optional methods only when the platform instance enables them.
- Registration defaults to `Invite only` with no public sign-up button on the hosted sign-in page.
- Administrators and tenant owners invite users from `Members` with `+ Invite member`.

## Inherited Quiet Precision Paper Samples

- [Hosted Sign-In App (`web-ui`)](./pages/01-signin-app/prototype.html) — [design brief](./pages/01-signin-app/design.md)
- [SuperAdmin Portal (`admin-ui`)](./pages/02-superadmin-portal/prototype.html) — [design brief](./pages/02-superadmin-portal/design.md)
- [DelegatedAdmin Portal (`admin-ui`)](./pages/03-delegated-admin-portal/prototype.html) — [design brief](./pages/03-delegated-admin-portal/design.md)

## Surface A: Tenant Portal

- **Mode:** `Operate`
- **Seed reference:** `surface-operate-r0-50e42fec1200`
- **Dealt indices:** `3, 1, 5` (index `3` leads)
- **Full 7-candidate list:** (1) Cobalt Dispatch Deck, (2) Evergreen Courtyard, (3) Saffron Stamp Ledger, (4) Terracotta Studio Roster, (5) Harbor Blueprint Grid, (6) Plum Chancery Console, (7) Moss & Chalk Directory.

| Deal | Option | Palette | Layout and Thesis | Honest Risk |
| --- | --- | --- | --- | --- |
| `OWNER INSPIRATION` | [**Warm Stone Sheet** (Locked)](./pages/04-tenant-portal-stone/prototype.html) ([brief](./pages/04-tenant-portal-stone/design.md)) | `#F9F7F4`, `#FFFFFF`, `#231F1D`, `#3B2F2A` | Alabaster stone sidebar with curved L-connector nav wrapping an inset white rounded sheet (no Tenant Vault browsing page). | Warm neutral restraint relies on crisp typography and iconography. |
| `THE ROLL` | **Saffron Stamp Ledger** | `#FBF8F3`, `#FFFFFF`, `#B45309`, `#1F2937` | Dual-pane charter index with warm rag paper and right policy inspector. | Amber tint leans toward finance if over-saturated. |
| `DEALT` | **Cobalt Dispatch Deck** | `#F4F6FB`, `#FFFFFF`, `#1E40AF`, `#0F172A` | Top-nav command band with no sidebar and left quick-action rail. | Top bar can crowd if sections exceed seven items. |
| `DEALT` | **Harbor Blueprint Grid** | `#F3F5F8`, `#FFFFFF`, `#0F4C81`, `#1E293B` | Breadcrumb header with tabular policy matrix and docked inheritance drawer. | Dense matrix can feel formal for small teams. |

## Surface B: `tenantapp-one` (OIDC Redirect App)

- **Mode:** `Operate`
- **Seed reference:** `surface-operate-r0-5a15914471f2`
- **Dealt indices:** `4, 6, 1` (index `4` leads)
- **Full 7-candidate list:** (1) Meridian Freight, (2) Kiln & Crumb, (3) Kestrel Ledger, (4) Alder Lab Notebook, (5) Folio Press, (6) Cinder Works, (7) Tidewater Archive.

| Deal | Option | Palette | Product World and Local Admin Panel | Honest Risk |
| --- | --- | --- | --- | --- |
| `OWNER INSPIRATION` | [**Skyline Glass Redirect** (Locked)](./pages/05-tenantapp-assay/prototype.html) ([brief](./pages/05-tenantapp-assay/design.md)) | `#8ECDF2`, `#E5F3FD`, `#14171F`, `#FFFFFF` | Luminous sky OIDC redirect card with clouds, orbital arcs, frosted glass, and glossy obsidian CTA opening into the Assay workspace and `tenantapp-one-vault`. | Sky-light backdrop suits modern cloud apps best. |
| `THE ROLL` | **Alder Lab Notebook** | `#F5F9FA`, `#FFFFFF`, `#0369A1`, `#334155` | Biotech bench protocol tracker with `PI`, `Bench Scientist`, and `QA Reviewer` vault roles. | Cool light tones sit close to Foundation Auth. |
| `DEALT` | **Cinder Works** | `#F4F4F0`, `#1C1E21`, `#B45309`, `#15803D` | Solar microgrid field ops with `Grid Engineer`, `Field Contractor`, and `Asset Auditor` roles. | Dark header needs disciplined link contrast. |
| `DEALT` | **Meridian Freight** | `#F1F5F9`, `#0C2D48`, `#C2410C`, `#0F172A` | Port berth and manifest dispatch with `Harbor Master`, `Customs Broker`, and `Carrier Viewer` roles. | Orange action accent needs restraint next to alerts. |

## Surface C: `tenantapp-two` (Embedded Sign-In App)

- **Mode:** `Operate`
- **Seed reference:** `surface-operate-r0-ccb78d3392a4` (previous roll retained for history; replaced by owner inspiration showcase)
- **Full-width prototype:** [06-tenantapp-two-embedded/prototype.html](./pages/06-tenantapp-two-embedded/prototype.html) ([brief](./pages/06-tenantapp-two-embedded/design.md))

| Deal | Option | Palette | Visual Direction and Embed Strategy | Honest Risk |
| --- | --- | --- | --- | --- |
| `OWNER INSPIRATION` | [**Versa Obsidian** (Locked)](./pages/06-tenantapp-two-embedded/prototype.html) | `#0B0F14`, `#10B981`, `#E9D28A`, `#0F1117` | Obsidian left showcase with emerald glow, serif display, KPI bar, 12-month chart, and `Inline`/`Popup`/`Iframe` tabs. | Dark showcase suits finance/data products best. |
| `OWNER INSPIRATION` | [**Havenly Coastal**](./pages/06-tenantapp-two-embedded/prototype.html) | `#1B3B48`, `#CBE6DE`, `#FFFFFF`, `#14453D` | Editorial alpine twilight pavilion SVG scene beside rounded-24px white card and forest pine pill CTA. | Atmospheric scenery suits hospitality/calm apps best. |
| `OWNER INSPIRATION` | [**Bloomly Studio**](./pages/06-tenantapp-two-embedded/prototype.html) | `#FAF5F0`, `#FFFFFF`, `#6D4CD4`, `#A78BFA` | Warm cream studio canvas with layered geometric desk SVG and floating white card accented in iris-lavender. | Soft studio warmth clashes with dense financial grids. |

## Decision Status

All four surface directions are locked for implementation.

- **Auth Service (`web-ui`, `admin-ui`):** **Quiet Precision Paper** (locked)
- **Tenant Portal (`tenant-portal`):** **Warm Stone Sheet** (locked)
- **`tenantapp-one`:** **Skyline Glass Redirect** + Assay Queue Precision workspace (locked)
- **`tenantapp-two`:** **Versa Obsidian** (locked)
