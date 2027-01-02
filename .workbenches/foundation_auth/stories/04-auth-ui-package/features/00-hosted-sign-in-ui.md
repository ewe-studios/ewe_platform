# Feature: Hosted Sign-In UI

## Glossary

- **Call to Action (CTA):** The primary button that starts or submits the main user action on a screen.
- **Content Security Policy (CSP):** A browser response header that limits which origins can embed the sign-in frame.
- **Hypertext Transfer Protocol (HTTP):** The protocol that carries web requests and response headers.
- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **User Interface (UI):** The screen layout, controls, and feedback shown to a person in a browser.
- **Web Authentication (WebAuthn):** The browser standard that creates and checks device passkeys.

## Context

The Hosted Sign-In UI authenticates users for one requesting tenant or product application.
It inherits **Quiet Precision Paper** from [design.md](../../../design/screens/pages/01-signin-app/design.md) and [auth-split-reference.jpg](../../../design/references/auth-split-reference.jpg).
Reviewers inspect the interactive layout in [prototype.html](../../../design/screens/pages/01-signin-app/prototype.html).

This surface contains zero administrative navigation, zero platform controls, and zero debug forms.
`Passkeys` stays on by default and cannot be turned off by any tenant configuration.
All six optional methods (`Password`, `Email Magic Link`, `Email 6-Digit Code`, `Google`, `Facebook`, `X`) start off.
Registration defaults to `invite_only` everywhere.
When `SuperAdmin` permits `open` registration and a tenant enables `open`, the sign-in screen shows public registration for that tenant.

The same surface also serves two focused onboarding routes:

- Platform owner setup at `/setup?email=...` accepts only the setup secret and lets the owner resend the setup email.
- Invited member activation at `/invite?token=...` always works under both `invite_only` and `open` registration.

For `tenantapp-two`, the sign-in route supports embedded frame mode at `/login?embed=1&tenant=...`.
Embedded frame mode relies on the configured `frame-ancestors` CSP header for that tenant application origin.

## Scenarios

```gherkin
Feature: Hosted Sign-In UI

  Rule: Default sign-in exposes Passkeys only and hides public registration

    Scenario: Default sign-in shows Passkeys only and hides public registration
      Given the instance uses default invite_only registration and enables only Passkeys
      When a visitor opens the hosted sign-in screen
      Then the screen shows the Passkeys action directly without a method selector grid
      And the screen hides all six optional sign-in methods
      And the screen hides public registration and displays an invite-only footer note

    Scenario: Hosted sign-in omits administrative navigation and debug forms
      Given a visitor uses the hosted sign-in screen
      When the screen finishes rendering
      Then the screen shows zero administrative navigation items
      And the screen shows zero debug forms or captured email inbox panels

  Rule: Tenant-configured sign-in renders only methods and registration enabled for that tenant

    Scenario: Tenant-configured sign-in shows Passkeys and Email 6-Digit Code only
      Given the instance allows Passkeys and Email 6-Digit Code
      And Northwind Labs enables Passkeys and Email 6-Digit Code only
      When a visitor opens the hosted sign-in screen for Northwind Labs
      Then the screen shows the Passkeys and Email 6-Digit Code controls in a tab list
      And the screen hides Password, Email Magic Link, Google, Facebook, and X

    Scenario: Tenant-configured sign-in shows all seven methods when both policies allow them
      Given the instance allows all seven sign-in methods
      And Northwind Labs enables all seven sign-in methods
      When a visitor opens the hosted sign-in screen for Northwind Labs
      Then the screen shows Google, Facebook, and X above the divider
      And the screen shows Passkeys, Password, Email Magic Link, and Email 6-Digit Code controls

    Scenario: Disabled tenant method stays hidden even when the instance allows it
      Given the instance allows Passkeys, Password, and Google
      And Northwind Labs enables Passkeys and Google only
      When a visitor opens the hosted sign-in screen for Northwind Labs
      Then the screen shows Passkeys and Google
      And the screen hides Password

    Scenario: Tenant-configured sign-in shows public registration when open registration is enabled
      Given SuperAdmin allows tenants to opt into open registration
      And Northwind Labs enables open public registration
      When a visitor opens the hosted sign-in screen for Northwind Labs
      Then the screen shows the public registration option for Northwind Labs
      And the screen hides the invite-only footer note

  Rule: Platform owner setup accepts only the setup secret and supports resending

    Scenario: Platform owner setup screen accepts only the setup secret
      Given the instance has no SuperAdmin yet
      When the deployer opens the owner setup route with the configured owner email
      Then the screen displays the read-only owner email address
      And the screen shows one masked setup secret input and the Verify and finish setup button
      And the screen hides public registration, tenant controls, and captured email panels

    Scenario: Platform owner resends the setup email with confirmation and cooldown
      Given the deployer is on the owner setup screen
      When the deployer selects Resend setup email
      Then the screen displays inline confirmation that a new setup email was sent
      And the resend button enters a cooldown state

    Scenario: Platform owner setup rejects an invalid setup secret inline
      Given the deployer is on the owner setup screen
      When the deployer submits an invalid setup secret
      Then the screen displays an inline validation error below the secret input
      And the setup screen stays open

    Scenario: Platform owner setup completes with a valid setup secret
      Given the deployer is on the owner setup screen
      When the deployer submits the valid setup secret
      Then the screen verifies ownership and completes platform owner setup
      And the setup route closes for future visitors

  Rule: Invited member activation always works under invite_only and open registration

    Scenario: Invited member activates an account from an invitation link
      Given Northwind Labs issued a pending invitation for Alex
      When Alex opens the invite activation route with the invitation token
      Then the screen displays Alex's invited email address as read-only
      And the screen presents passkey setup as the default activation step
      And the screen hides public registration controls

    Scenario: Invited member activation works when open registration is enabled
      Given Northwind Labs enables open public registration
      And Northwind Labs issued a pending invitation for Alex
      When Alex opens the invite activation route with the invitation token
      Then the screen displays Alex's invited email address as read-only
      And the screen presents passkey setup as the default activation step

    Scenario: Invalid invitation token blocks activation cleanly
      Given no valid pending invitation matches the supplied token
      When a visitor opens the invite activation route with the invalid token
      Then the screen displays an inline invitation error message
      And the screen grants no account activation

  Rule: Embedded frame mode renders cleanly under configured frame-ancestors policy

    Scenario: Embedded frame mode renders for tenantapp-two with configured frame-ancestors
      Given tenantapp-two is registered as an allowed frame ancestor for Northwind Labs
      When tenantapp-two loads the embedded sign-in route for Northwind Labs
      Then the HTTP response includes a CSP frame-ancestors header naming tenantapp-two's origin
      And the embedded screen renders Northwind Labs's enabled sign-in methods cleanly
      And the embedded screen omits showcase chrome, administrative links, and public registration

    Scenario: Embedded frame mode blocks an unconfigured origin via frame-ancestors
      Given an untrusted origin is not registered as a frame ancestor for Northwind Labs
      When the untrusted origin requests the embedded sign-in route for Northwind Labs
      Then the HTTP response frame-ancestors policy excludes the untrusted origin
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| `open_sign_in` | Query | A visitor opens the hosted sign-in screen for default or a named tenant | Displays enabled methods and shows public registration only when the tenant enables `open`. |
| `open_owner_setup` | Query | The deployer opens `/setup?email=...` on an unclaimed instance | Displays the read-only owner email, masked setup secret field, and resend control. |
| `resend_setup_email` | Behaviour | The deployer selects `Resend setup email` | Requests a new setup email, displays inline confirmation, and starts the cooldown timer. |
| `submit_owner_setup_secret` | Behaviour | The deployer submits the setup secret | Completes ownership when valid or shows an inline error when invalid. |
| `open_invite_activation` | Query | An invited person opens `/invite?token=...` | Displays the read-only invited email and passkey setup under both `invite_only` and `open` policies. |
| `open_embedded_sign_in` | Query | A tenant application loads `/login?embed=1&tenant=...` | Returns the configured `frame-ancestors` policy and renders the compact tenant sign-in form. |

## Scope

**Inside.** Default sign-in posture, tenant-filtered method rendering, tenant-scoped `open` registration display, `/setup` completion and resend, `/invite` activation, and `/login?embed=1&tenant=...` embedded frame rendering.

**Outside.** Platform administration, tenant portal administration, vault management, and the independent designs of `tenantapp-one` and `tenantapp-two` (built separately with `foundation_ui` and `ewe_ui`).

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | `Passkeys` stays enabled on every sign-in configuration. |
| L2 | Bound | Each optional method appears only when both the instance and the tenant enable it. |
| L3 | Bound | Public registration appears only when `SuperAdmin` permits `open` registration and the tenant enables `open`. |
| L4 | Bound | `/setup` accepts only the setup secret and never displays debug inbox panels or setup secrets. |
| L5 | Bound | `/invite` works under both `invite_only` and `open` registration for valid pending tokens. |
| L6 | Security | Embedded frame mode permits framing only by origins listed in the tenant's configured `frame-ancestors` policy. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Disabled sign-in methods never appear on the hosted sign-in screen. |
| I2 | The hosted sign-in screen never shows administrative navigation, debug forms, or captured email panels. |
| I3 | An invalid setup secret leaves setup open and grants no owner authority. |
| I4 | An invalid invitation token activates no account and grants no membership. |
| I5 | An untrusted origin never appears in the `frame-ancestors` CSP header. |

## Verification

This feature is verified through the executable specification and live browser checks defined in [core.md](../plans/technicals/00-hosted-sign-in-ui/core.md).
Each scenario maps one-to-one to a live test against the real local Cloudflare Worker harness and browser driver.
Visual output compares against [auth-split-reference.jpg](../../../design/references/auth-split-reference.jpg) and owner-approved desktop baselines.
