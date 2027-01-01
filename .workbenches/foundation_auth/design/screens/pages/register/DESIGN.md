# Screen Design: Register (`/register`)

## Visual Reference

![Auth Split-Screen Reference](../../../references/auth-split-reference.jpg)

This specification applies [DESIGN.md](../../../core/DESIGN.md) to the dedicated `/register` account creation page.

## Purpose and Boundary

`/register` creates new user accounts in `foundation_auth` and stays strictly separate from `/login`.
Before SuperAdmin ownership is established, `GET /register` returns a Hypertext Transfer Protocol (HTTP) `302` redirect to `/setup`.
After SuperAdmin ownership is established, `/register` enforces invitation-only admission and blocks public self-signup.
Opening `GET /register` without a valid `?invite=<token>` displays an `"Invitation required"` gate with an invitation token input and a link back to `/login`.
Opening `GET /register?invite=<token>` or submitting a valid pending invitation token unlocks all four registration methods bound to the invited email address.
Existing users navigate to `/login` through the footer link.
`/register` never renders a captured email inbox drawer and never calls `/api/demo/outbox`.

## Layout Architecture

- **Desktop (`>= 960px`):** Equal two-column `50% / 50%` split layout mirroring `/login` with `min-height: 100vh` and `#FFFFFF` left pane over `#F8F9FB` right showcase.
- **Mobile (`< 960px`):** Single-column stacked layout placing the registration pane first (`24px` horizontal padding).
- **Left Pane (`#FFFFFF`):** Centered vertical column with `max-width: 380px`.

## Left Pane Structure (Top to Bottom)

1. **Brand Mark:** Centered `40px x 40px` `#0F172A` rounded square (`10px` radius) with a white `1.5px` stroke Scalable Vector Graphics (SVG) brand emblem.
2. **Heading and Subtitle:** Centered `"Create your account"` (`24px`, weight `700`, `#111827`) omits eyebrow kickers. Below it sits `"Select a method to register your Foundation Auth identity."` (`14px`, `#525B6B`).
3. **Shared Email Input:** Full-width **Email** field (`1px solid #E5E7EB`, `40px` height, `8px` radius) positioned at the top above the method selector.
   - Switching registration methods preserves the typed email address without clearing input state.
4. **Four-Option Method Selector:** Clean `2x2` or `4-item` grid of selectable method tabs with `1.5px` stroke inline SVG icons:
   - `Password`
   - `Passkeys`
   - `Email magic link`
   - `Email magic code`
5. **Independent Method Forms:** Each option renders an isolated form container so password rules never block Passkeys, magic link, or magic code submission:
   - **Password:** Pairs the shared email input with optional **Username** and **Password** with an eye SVG toggle. A full-width `#0F172A` `"Create account"` Call to Action (CTA) button (`44px` height) submits it.
   - **Passkeys:** Pairs the shared email input with optional **Passkey device name** (`"MacBook Touch ID"`) and `"Register with Passkey"` CTA button. It triggers Web Authentication (WebAuthn) credential creation.
   - **Email magic link:** Pairs the shared email input with concise text and a `"Send magic link"` button. Users check their inbox for the sign-in link.
   - **Email magic code:** Sends a code with `"Send 6-digit code"`. After sending, it shows a six-digit input and `"Verify & create account"` button.
6. **Inline Validation and Feedback:** Shows a `#DC2626` circular exclamation SVG icon beside `13px` `#DC2626` error copy directly under the relevant input.
7. **Footer Link:** Centered `"Already have an account? Sign in"` links directly to `/login`. A centered footer label sits below without any inbox drawer button.

## Right Pane Structure (Showcase)

- **Surface:** `#F8F9FB` rounded panel (`16px` radius) with subtle `16px` dot grid matching `/login`.
- **Header:** Centered `"One Identity. Multi-Tenant Ready."` (`22px`, weight `700`, `#111827`) and `"Register once with passkeys, password, or verified email."` (`14px`, `#525B6B`).
- **3x3 Node Constellation:** A `280px x 280px` dashed constellation links the central `64px` `#0F172A` tile to eight `48px` `#FFFFFF` tiles. Outer tiles use `12px` radius, `1px solid #ECEEF2`, and shadow `0 4px 14px rgba(15, 23, 42, 0.06)`.
- **Carousel Indicator:** Three bottom horizontal dots (`#0F172A` active dot, two `#D1D5DB` dots).

## Accessibility & Form Isolation Rules

- Each method tab mounts or activates an independent `<form>` element so HTML constraint validation runs only for the active method.
- Pressing `Enter` inside the **Passkey device name** field submits only the Passkeys form.
- Every input associates an explicit `<label for="...">` element with `#374151` readable ink.
