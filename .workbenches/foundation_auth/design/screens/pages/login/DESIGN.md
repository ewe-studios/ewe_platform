# Screen Design: Login (`/login`)

## Visual Reference

![Auth Split-Screen Reference](../../../references/auth-split-reference.jpg)

This specification applies [DESIGN.md](../../../core/DESIGN.md) to the dedicated `/login` sign-in page.

## Purpose and Boundary

`/login` authenticates existing users into `foundation_auth` and handles no account registration forms.
New users navigate to `/register` through the footer link.

## Layout Architecture

- **Desktop (`>= 960px`):** A two-column `50% / 50%` split layout fills full viewport height (`min-height: 100vh`). The right showcase has `16px` outer padding.
- **Mobile (`< 960px`):** Single-column stacked layout placing the sign-in pane first (`24px` horizontal padding) and hiding or stacking the showcase below.
- **Left Pane (`#FFFFFF`):** Vertically and horizontally centered container with `max-width: 380px`.

## Left Pane Structure (Top to Bottom)

1. **Brand Mark:** Centered `40px x 40px` `#0F172A` rounded square (`10px` radius) with a white `1.5px` stroke shield or key Scalable Vector Graphics (SVG) glyph.
2. **Heading and Subtitle:** Centered `"Sign in to Foundation Auth"` (`24px`, weight `700`, `#111827`) omits eyebrow kickers. Below it sits `"Choose your sign-in method to continue."` (`14px`, `#525B6B`).
3. **Shared Email Input:** Full-width **Email** field (`1px solid #E5E7EB`, `40px` height, `8px` radius) positioned above the method selector.
   - Switching authentication methods preserves the current email value in state and never clears it.
4. **Four-Option Method Selector:** Clean `2x2` or `4-item` grid of selectable method buttons with `1.5px` stroke inline SVG icons:
   - `Password` (lock icon)
   - `Passkeys` (fingerprint or key icon)
   - `Email magic link` (link or envelope icon)
   - `Email magic code` (hash or keypad icon)
   - Active method uses `#111827` border, `#F8F9FB` subtle tint, and `#111827` weight `600` text.
5. **Method-Specific Panel:** Renders only the fields required by the selected method:
   - **Password:** Renders a password input with an eye SVG toggle, inline error slot, `"Remember me"`, and `"Forgot password?"`. A full-width `#0F172A` `"Sign in"` Call to Action (CTA) button (`44px` height) submits it.
   - **Passkeys:** Concise helper text explaining Web Authentication (WebAuthn) verification for the entered email, plus full-width `#0F172A` `"Sign in with Passkey"` CTA button.
   - **Email magic link:** Concise note that the link sends to the entered email, plus full-width `#0F172A` `"Send magic link"` CTA button.
   - **Email magic code:** An initial `"Send 6-digit code"` CTA button requests a code. Once sent, the panel reveals a six-digit tabular input and `"Verify & sign in"` button.
6. **Inline Error Message:** Displays a `#DC2626` circular exclamation SVG icon beside `13px` `#DC2626` error text directly below the failing field.
7. **Demo Captured Inbox Drawer:** An `"Open Demo Captured Inbox"` toggle sits below the CTA button. It expands an inline `#F8F9FB` panel (`1px solid #ECEEF2`, `12px` radius).
   - Lists recent captured magic links and six-digit codes for one-click sign-in verification during local evaluation.
8. **Footer Link:** Centered `"New to Foundation Auth? Create an account"` linking directly to `/register`.

## Right Pane Structure (Showcase)

- **Surface:** `#F8F9FB` rounded panel (`16px` radius) featuring a subtle `16px` radial dot grid (`#D1D5DB` dots at low opacity).
- **Header:** Centered `"Secure Access Across Every Tenant."` (`22px`, weight `700`, `#111827`) and `"Password, passkey, and email sign-in in one unified flow."` (`14px`, `#525B6B`).
- **3x3 Node Constellation:** A centered `280px x 280px` grid places one `64px x 64px` `#0F172A` brand tile (`14px` radius) at center. Eight `48px x 48px` `#FFFFFF` tiles surround it (`12px` radius, `1px solid #ECEEF2`, shadow `0 4px 14px rgba(15, 23, 42, 0.06)`).
  - Thin `1px dashed #D1D5DB` SVG lines connect the central node to all eight outer tiles.
  - Each outer tile holds one `1.5px` stroke SVG icon. Icons represent WebAuthn, OpenID Connect (OIDC), tenant isolation, audit logging, email verification, Cloudflare D1 database (D1) storage, sessions, and roles.
- **Carousel Indicator:** Three bottom horizontal dots (`#0F172A` active pill, two `#D1D5DB` circles).

## Accessibility & Keyboard Rules

- Pressing `ArrowLeft` or `ArrowRight` moves focus across the four method selector options with `role="tablist"` and `aria-selected`.
- Focus outlines use `2px solid #0F172A` with `2px` offset.
- Error containers set `role="alert"` and `aria-live="polite"`.
