# Screen Design: First-Time Platform Setup (`/setup`)

## Visual Reference

![Auth Split-Screen Reference](../../../references/auth-split-reference.jpg)

This specification applies [DESIGN.md](../../../core/DESIGN.md) to the dedicated `/setup` first-time SuperAdmin onboarding page.

## Purpose and Boundary

`/setup` establishes the sole SuperAdmin owner when the platform has no owner record in the `super_admin` table.
Both `PLATFORM_SETUP_SECRET` and `PLATFORM_OWNER_EMAIL` must be configured through `foundation-secrets` or deployment secrets before setup can start.
If either value is absent, setup fails closed and `/setup` displays an inline warning naming the missing configuration.
While platform ownership is open, `GET /`, `GET /login`, `GET /register`, and `GET /dashboard` return Hypertext Transfer Protocol (HTTP) `302` redirects to `/setup`.
Once the deployer claims SuperAdmin ownership, `GET /setup` permanently closes and returns HTTP `302` to `/dashboard` when signed in or `/login` when signed out.
`/setup` never links to `/login` or `/register`, never displays a captured email inbox drawer, and never prints or pre-fills the bootstrap secret value.

## Layout Architecture

- **Desktop (`>= 960px`):** A two-column `50% / 50%` split layout fills full viewport height (`min-height: 100vh`). The right showcase has `16px` outer padding.
- **Mobile (`< 960px`):** Single-column stacked layout places the onboarding column first and hides the right showcase pane. All controls avoid horizontal overflow at `390px` width.
- **Left Pane (`#FFFFFF`):** Vertically and horizontally centered container with `max-width: 420px`.

## Left Pane Structure (Top to Bottom)

1. **Brand Mark:** Centered `40px x 40px` `#0F172A` rounded square (`10px` radius) with a white `1.75px` stroke shield Scalable Vector Graphics (SVG) glyph.
2. **Heading and Subtitle:** Centered `"Welcome, SuperAdmin"` (`24px`, weight `700`, `#111827`) omits eyebrow kickers. Below it sits `"Verify your email and bootstrap secret to claim sole ownership of this platform."` (`14px`, `#525B6B`).
3. **Three-Step Horizontal Progress Indicator:** Compact horizontal bar showing `1. Account`, `2. Secret`, and `3. Verify`.
   - Active step uses `#FFFFFF` fill, `1px solid #E5E7EB` border, and `#111827` weight `600` text.
   - Completed steps display a `#DCFCE7` / `#15803D` check SVG icon.
   - Opening `/setup` with an active session resumes automatically at Step 2 (`2. Secret`).
4. **Signed-In Owner Pill (Steps 2 and 3):** Displays `"Signed in as <email>"` beside a subtle `"Use another email"` button that signs out and returns to Step 1.
5. **Step 1 — SuperAdmin Account:**
   - Two-option mode toggle switches between `"Create owner account"` (default) and `"Sign in with existing account"`.
   - Shared **Email** input stays above the method selector and preserves its value across mode and method changes.
   - Four-option method selector supports `Password`, `Passkeys`, `Email magic link`, and `Email magic code` using independent forms and `1.5px` stroke inline SVG icons.
   - Successful sign-in advances directly to Step 2.
6. **Step 2 — Bootstrap Secret:**
   - Empty password input (`type="password"`) with placeholder `"Enter your PLATFORM_SETUP_SECRET"` and an eye SVG visibility toggle.
   - Full-width `#0F172A` `"Send mailbox proof"` Call to Action (CTA) button (`44px` height) calls `POST /auth/v1/platform/ownership/start`.
   - Success advances to Step 3 with an inline green confirmation banner. Invalid secrets show a `#DC2626` inline error banner and keep setup open.
7. **Step 3 — Confirm Platform Ownership:**
   - Text input accepts the mailbox proof token (`placeholder="Paste verification token from email"`).
   - Opening `/setup?ownership_token=<token>` pre-fills the token input and opens Step 3 cleanly.
   - Full-width `#0F172A` `"Claim SuperAdmin ownership"` CTA button calls `POST /auth/v1/platform/ownership/claim` and redirects to `/dashboard` on success.
8. **Footer:** Centered `"Foundation Auth — First-Time Platform Setup"` with zero links to `/login`, `/register`, or `/api/demo/outbox`.

## Right Pane Structure (Showcase)

- **Surface:** `#F8F9FB` rounded panel (`16px` radius) with a subtle `18px` radial dot grid (`#D1D5DB`).
- **Header:** Centered `"Establish Sole Platform Ownership."` (`24px`, weight `700`, `#111827`) and `"Claim the single SuperAdmin role with mailbox verification before any tenant exists."` (`14px`, `#525B6B`).
- **3x3 Node Constellation:** A `340px x 340px` dashed constellation links the central `66px` `#0F172A` shield tile to eight `52px` `#FFFFFF` capability tiles with `1.5px` stroke SVG icons.
- **Carousel Indicator:** Three bottom horizontal dots inside a white pill (`#0F172A` active pill, two `#D1D5DB` circles).

## Accessibility & Keyboard Rules

- Method tabs implement `role="tablist"`, `aria-selected`, and `ArrowLeft` / `ArrowRight` keyboard focus movement.
- Step progress uses an ordered list with `aria-current="step"` on the active step.
- Focus outlines use `2px solid #0F172A` with `2px` offset. Error banners use `role="alert"` and `aria-live="polite"`.
