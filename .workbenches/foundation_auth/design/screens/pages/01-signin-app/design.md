# Hosted Sign-In App (`web-ui`)

## Purpose and Boundary

The hosted sign-in application (`web-ui`) authenticates users for one requesting tenant or product application.
It inherits **Quiet Precision Paper** from [DESIGN.md](../../../core/DESIGN.md) and [auth-split-reference.jpg](../../../references/auth-split-reference.jpg).
This standalone surface contains zero administrative navigation, zero platform controls, and zero debug forms.
It also renders the secret-only Platform Owner Setup screen at `/setup?email=...` and the invitation activation screen at `/invite?token=...`.

## Glossary

- **Call to Action (CTA):** The primary button that starts or submits the main user action.
- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **Scalable Vector Graphics (SVG):** Vector icons rendered inline with no external file requests.
- **Web Authentication (WebAuthn):** The browser standard that creates and checks device passkeys.

## Layout Architecture

- **Desktop (`>= 960px`):** A two-column `50% / 50%` split layout fills the viewport height (`min-height: 100vh`).
- **Mobile (`< 960px`):** A single-column layout places the sign-in form first and hides the showcase panel.
- **Left Pane (`#FFFFFF`):** Centered form container with `max-width: 380px` and generous vertical rhythm.
- **Right Pane (`#F8F9FB`):** Rounded showcase panel (`16px` radius) with a subtle `16px` dot grid and `16px` outer margin.

## Locked Policy Defaults

1. **`Passkeys` is always on:** Every tenant configuration includes `Passkeys`. No profile can disable it.
2. **Optional methods start off:** `Password`, `Email Magic Link`, `Email 6-Digit Code`, `Google`, `Facebook`, and `X` appear only when both the instance and tenant enable them.
3. **Invite-only registration default:** The sign-in page shows no public registration button. A quiet footer note tells uninvited users to contact their workspace administrator.
4. **Invitation activation route:** Invited users arrive through `/invite?token=...` with a read-only invited email and passkey setup as the default step.

## Dynamic Sign-In Method Rendering

| Method | Status by Default | UI Control |
| --- | --- | --- |
| Passkeys | Always on | One-click WebAuthn prompt with automatic device detection |
| Password | Off | Password input with show/hide toggle and remember checkbox |
| Email Magic Link | Off | Single-use link trigger with inline confirmation |
| Email 6-Digit Code | Off | Trigger button revealing a 6-digit tabular numeric input |
| Google, Facebook, X | Off | Full-width or three-column outlined buttons above `or` divider |

When only `Passkeys` is enabled, the form hides the method selector grid and presents the passkey action directly.
When two or more non-social methods are enabled, the selector uses `role="tablist"` with keyboard arrow support.

## Platform Owner Setup Screen (`/setup?email=...`)

- Heading reads `Complete platform owner setup` with no eyebrow kicker.
- Read-only email field displays the configured owner address (`elena.rostova@foundation.local`).
- Single masked setup token field accepts the one-time token from the owner email.
- Secondary `Resend setup email` button shows inline confirmation and a cooldown timer.
- Primary `#0F172A` CTA button reads `Verify and finish setup`.

## Prototype Preview States

A compact bottom-left control pill lets reviewers switch among five states:

1. `Default (Passkeys only)` — Default instance posture with invite-only footer.
2. `Passkey + Code` — Tenant with `Passkeys` and `Email 6-Digit Code` enabled.
3. `All methods` — Instance and tenant with all seven methods enabled (`Passkeys` plus all six optional methods).
4. `Invited member` — `/invite?token=...` activation flow with read-only email and passkey registration.
5. `Owner setup` — Secret-only `/setup?email=...` completion screen.

## Craft and Accessibility Rules

- Primary CTA buttons use `#0F172A` (never workspace teal).
- Labels and helper copy use `#374151`, `#4B5563`, or `#525B6B` for `>= 4.5:1` contrast.
- Zero emoji characters, zero uppercase eyebrow kickers, and zero nested bordered cards appear.
- Interactive controls use `2px` `#0F172A` focus-visible outlines with `2px` offset.

## Interactive Prototype

Open [prototype.html](./prototype.html) directly in any browser with no network connection required.
