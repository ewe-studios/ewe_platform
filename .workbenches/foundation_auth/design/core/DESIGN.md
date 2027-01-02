---
name: Foundation Auth
description: Light-mode authentication split-screens and multi-tenant administrative console.
colors:
  surface-pure: "#FFFFFF"
  canvas-workspace: "#F7F8FA"
  surface-showcase: "#F8F9FB"
  surface-nav-active: "#F3F4F6"
  border-subtle: "#ECEEF2"
  border-control: "#E5E7EB"
  ink-primary: "#111827"
  ink-cta: "#0F172A"
  ink-label: "#374151"
  ink-accessible: "#4B5563"
  ink-secondary: "#525B6B"
  ink-muted: "#6B7280"
  ink-decorative: "#9CA3AF"
  accent-teal: "#0F766E"
  accent-teal-hover: "#115E59"
  tile-amber: "#B45309"
  tile-indigo: "#4F46E5"
  tile-coral: "#C2410C"
  tile-green: "#4D7C0F"
  badge-active-bg: "#DCFCE7"
  badge-active-fg: "#15803D"
  badge-pending-bg: "#FEF3C7"
  badge-pending-fg: "#B45309"
  badge-danger-bg: "#FEE2E2"
  badge-danger-fg: "#B91C1C"
  badge-neutral-bg: "#F3F4F6"
  badge-neutral-fg: "#374151"
  error-inline: "#B91C1C"
typography:
  display:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "1.5rem"
    fontWeight: 700
    lineHeight: 1.25
    letterSpacing: "-0.025em"
  heading:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "1.25rem"
    fontWeight: 600
    lineHeight: 1.3
    letterSpacing: "-0.02em"
  subheading:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "1rem"
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "-0.01em"
  body:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.5
    letterSpacing: "0em"
  control:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 500
    lineHeight: 1.25
    letterSpacing: "0em"
  label:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: "0em"
  metric:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif"
    fontSize: "1.625rem"
    fontWeight: 700
    lineHeight: 1.15
    letterSpacing: "-0.02em"
rounded:
  sm: "8px"
  md: "10px"
  lg: "12px"
  xl: "14px"
  showcase: "16px"
  pill: "9999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
  xxl: "24px"
components:
  button-auth-primary:
    backgroundColor: "{colors.ink-cta}"
    textColor: "{colors.surface-pure}"
    rounded: "{rounded.sm}"
    padding: "11px 16px"
    height: "44px"
  button-dashboard-primary:
    backgroundColor: "{colors.accent-teal}"
    textColor: "{colors.surface-pure}"
    rounded: "{rounded.sm}"
    padding: "8px 14px"
    height: "36px"
  button-dashboard-primary-hover:
    backgroundColor: "{colors.accent-teal-hover}"
    textColor: "{colors.surface-pure}"
    rounded: "{rounded.sm}"
    padding: "8px 14px"
    height: "36px"
  card-surface:
    backgroundColor: "{colors.surface-pure}"
    rounded: "{rounded.lg}"
    padding: "20px"
  input-field:
    backgroundColor: "{colors.surface-pure}"
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.sm}"
    padding: "10px 12px"
    height: "40px"
  nav-item-active:
    backgroundColor: "{colors.surface-nav-active}"
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.sm}"
    padding: "8px 12px"
    height: "38px"
---

# Design System: Foundation Auth

## Overview

**Creative North Star: "Quiet Precision Paper"**

Foundation Auth uses a crisp, high-clarity light-mode interface across authentication and administration.
Pure white foreground panes sit over cool neutral workspaces with thin hairline borders and restrained accent colors.
Two owner visual references bind this system:

- Authentication split-screen reference: ![Auth Split-Screen Reference](../references/auth-split-reference.jpg)
- Administrative dashboard reference: ![Admin Dashboard Reference](../references/admin-dashboard-reference.jpg)

**Key Characteristics:**
- Pure white cards, sidebars, and form columns over cool `#F7F8FA` and `#F8F9FB` secondary planes.
- Flat bordered surfaces instead of heavy drop shadows, reserving subtle shadow for floating authentication constellation nodes.
- Dark `#0F172A` Call to Action (CTA) fills on authentication screens and focused `#0F766E` teal actions inside the workspace.
- Clean `1.5px` stroke inline Scalable Vector Graphics (SVG) icons throughout navigation, method selectors, and Key Performance Indicator (KPI) tiles.

## Colors

### Primary
- **Auth CTA Dark (`#0F172A`):** Primary authentication submit button and central brand mark fill.
- **Workspace Teal (`#0F766E`, hover `#115E59`):** Primary `+` creation buttons and active positive action focus inside `/dashboard`.

### Secondary
- **KPI Icon Tiles:** Amber (`#B45309`), Indigo (`#4F46E5`), Coral (`#C2410C`), and Green (`#4D7C0F`) square icon backdrops on overview metric cards. All meet `>= 4.5:1` contrast with white icons.
- **Semantic Status Badges:** Soft pills show state. Active uses `#DCFCE7` and `#15803D`. Pending uses `#FEF3C7` and `#B45309`. Revoked uses `#FEE2E2` and `#B91C1C`. Neutral uses `#F3F4F6` and `#374151`.
- **Inline Error Red (`#B91C1C`):** Validation icon and error message text directly beneath invalid inputs (`5.91:1` on `#FEF2F2`).

### Neutral
- **Pure Surface (`#FFFFFF`):** Form panes, sidebar, top bar, KPI cards, and table containers.
- **Workspace Canvas (`#F7F8FA`):** Main administrative background canvas behind cards.
- **Showcase Dotted Surface (`#F8F9FB`):** Right-hand authentication showcase panel with a subtle dot grid.
- **Active Navigation Pill (`#F3F4F6`):** Highlighted sidebar route item fill.
- **Hairline Borders (`#ECEEF2` and `#E5E7EB`):** Structural card borders (`#ECEEF2`) and interactive control outlines (`#E5E7EB`).
- **Ink Hierarchy:** Primary ink `#111827`, readable form labels `#374151`, accessible metadata `#4B5563` and `#525B6B`, secondary text `#6B7280`, and decorative-only muted markers `#9CA3AF`.

**The Accessible Contrast Rule.** Readable text and form metadata maintain at least `4.5:1` contrast against `#FFFFFF` or `#F7F8FA` using `#4B5563` or darker. Reserve `#9CA3AF` exclusively for large decorative dots or non-essential hints.

**The Dual-Domain Action Rule.** Authentication pages use `#0F172A` for primary submission buttons, while the administrative workspace uses `#0F766E` teal for primary creation buttons.

## Typography

**Primary Font Stack:** `Plus Jakarta Sans, Inter, system-ui, -apple-system, sans-serif`
Load a local or self-contained geometric sans-serif stack with instant system fallback so external font failures never block rendering.

### Hierarchy
- **Display (`24px` / `1.5rem`, weight `700`, line-height `1.25`, tracking `-0.025em`):** Authentication page headings and showcase titles.
- **Heading (`20px` / `1.25rem`, weight `600`, line-height `1.3`, tracking `-0.02em`):** Workspace section titles such as `Overview`.
- **Subheading (`16px` / `1rem`, weight `600`, line-height `1.4`, tracking `-0.01em`):** Card headers and table titles.
- **Metric (`26px` / `1.625rem`, weight `700`, line-height `1.15`, tracking `-0.02em`):** Overview KPI numbers using `font-variant-numeric: tabular-nums`.
- **Body (`14px` / `0.875rem`, weight `400`, line-height `1.5`):** Subtitles, table cells, and descriptive text.
- **Control (`14px` / `0.875rem`, weight `500`, line-height `1.25`):** Buttons, method tabs, and sidebar links.
- **Label (`13px` / `0.8125rem`, weight `500`, line-height `1.3`):** Input field labels and table column headers.

**The Tabular Numerals Rule.** Apply `font-variant-numeric: tabular-nums` to all KPI counters, timestamps, and pagination indices so columns stay vertically aligned.

## Layout

- **Authentication Split-Screen:** A `50% / 50%` desktop grid fills `100vh`. It places the centered form (`max-width: 380px`) on the left and the showcase on the right. Below `960px`, the layout stacks vertically with the form first.
- **Administrative Shell:** A fixed `228px` left sidebar pairs with a `64px` top bar and a fluid `#F7F8FA` workspace padded at `24px`.
- **Grid Rhythm:** KPI strips use four equal columns with `16px` gaps on desktop, collapsing to two columns on tablet and one column on mobile. Section blocks separate by `20px`.

## Elevation & Depth

- **Flat Bordered Cards:** Administrative cards, sidebars, and tables rely strictly on `1px solid #ECEEF2` borders over `#F7F8FA` with zero resting box shadows.
- **Floating Constellation Nodes:** Only the 8 capability tiles and central brand mark use a light shadow (`0 4px 14px rgba(15, 23, 42, 0.06)`).
- **No Stacked Ghost Shadows:** Never combine a thick border with a heavy shadow on standard cards or form inputs.

## Shapes

- **Controls and Inputs:** Use `8px` corner radius on inputs, buttons, search bars, and sidebar navigation pills.
- **Brand Mark and Constellation Tiles:** Use `10px` radius on the compact auth brand square and `12px` to `14px` radius on constellation nodes.
- **Cards and Showcase Panel:** Use `12px` radius on workspace cards and `16px` radius on the dotted showcase panel.
- **Status Pills:** Use full pill radius (`9999px`) on status badges and unread count chips.

## Components

- **Primary Auth CTA Button:** Full-width `#0F172A` fill, `#FFFFFF` text, `44px` height, `8px` radius, subtle hover darkening, and visible `#0F172A` focus outline.
- **Primary Workspace CTA Button:** `#0F766E` fill (`#115E59` hover), `#FFFFFF` text, `36px` height, `8px` radius, with a leading `+` SVG icon.
- **Text Input Field:** `#FFFFFF` fill, `1px solid #E5E7EB` border, `40px` height, `8px` radius, clear `#374151` label above, and optional right-aligned visibility toggle.
- **Method Selector Segmented Grid:** Four compact bordered buttons (`Password`, `Passkeys`, `Email magic link`, `Email magic code`) display `1.5px` stroke SVG icons. Active buttons show border emphasis.
- **KPI Metric Card:** `#FFFFFF` fill, `1px solid #ECEEF2` border, `12px` radius, `20px` padding, colored `36px` icon tile, label, and large tabular metric.
- **Data Table Container:** `#FFFFFF` card holding a search-and-filter toolbar, hairline row dividers (`1px solid #F3F4F6`), soft status pills, and inline action panels.
- **Inline Validation Alert:** Horizontal flex row pairing a `#B91C1C` circular exclamation SVG icon with `13px` `#B91C1C` error copy.
- **Sidebar Navigation Item:** Full-width row (`38px` height, `8px` radius) switching between `#F3F4F6` active fill and transparent resting fill.

## Do's and Don'ts

### Do:
- **Do** use clean `1.5px` stroke inline SVG icons for every control, navigation item, and metric tile.
- **Do** keep typography geometric, headings direct without eyebrow kickers, and numerals tabular.
- **Do** keep `#0F766E` teal scoped to primary administrative workspace buttons and positive highlight metrics.
- **Do** keep interactive panels, validations, and captured email previews inline inside clean bordered containers.

### Do not:
- **Do not** use dark-mode neon gradients, glassmorphism blurs, or decorative glow backgrounds.
- **Do not** place small uppercase eyebrow kickers above section or page headings.
- **Do not** nest bordered cards inside other bordered cards or stack double shadows.
- **Do not** use emoji characters anywhere in buttons, headings, navigation items, or metric tiles.
