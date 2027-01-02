# Feature: Auth Service Admin Portal UI

## Glossary

- **Coordinated Universal Time (UTC):** The standard time zone used for audit log and vault timestamps.
- **Identifier (ID):** A unique value that names a tenant, client application, or instance.
- **JSON Web Key Set (JWKS):** The public key document that lets client applications verify signed tokens.
- **Key Performance Indicator (KPI):** A summary metric card shown on the overview page.
- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **Uniform Resource Identifier (URI):** A formatted address string such as the authorized redirect address.
- **Uniform Resource Locator (URL):** A web address for discovery or key endpoints.
- **User Interface (UI):** The screens, navigation, modals, and controls presented in a browser.
- **Web Authentication (WebAuthn):** The browser standard that creates and checks device passkeys.

## Context

The Auth Service Admin Portal UI serves two administrative roles in **Quiet Precision Paper**:

- The `SuperAdmin` view follows [02-superadmin-portal/design.md](../../../design/screens/pages/02-superadmin-portal/design.md) and [prototype.html](../../../design/screens/pages/02-superadmin-portal/prototype.html).
- The `DelegatedAdmin` view follows [03-delegated-admin-portal/design.md](../../../design/screens/pages/03-delegated-admin-portal/design.md) and [prototype.html](../../../design/screens/pages/03-delegated-admin-portal/prototype.html).
- Both views follow [admin-dashboard-reference.jpg](../../../design/references/admin-dashboard-reference.jpg).

The `SuperAdmin` sees all eight navigation pages: `Overview`, `Platform Ownership`, `Tenants`, `Members`, `Security`, `Vault`, `Audit Log`, and `Alerts`.
`Members` opens the `+ Invite member` modal and contains zero debug tabs.
`Security` splits into two panels: **Platform Admin Sign-In** (Panel 1) and **Allowed Methods for Tenants** (Panel 2).
Panel 2 also controls whether tenants may opt into `open` public registration instead of the default `invite_only`.
`Vault` exposes metadata and masked values only, never raw secret values.

The `DelegatedAdmin` sees `Overview`, `My Tenants`, `Members`, `Audit Log`, `Alerts`, and `Access Scope`.
When granted vault-access scope, the `DelegatedAdmin` also sees `Vault`, limited strictly to assigned tenants.
`Overview` renders full-width with no `Boundary summary` sidebar.
`Platform Ownership`, global sign-in policy, `Platform Vault`, and unassigned tenants remain hidden and denied.

## Scenarios

```gherkin
Feature: Auth Service Admin Portal UI

  Rule: SuperAdmin sees full platform navigation and zero debug tabs

    Scenario: SuperAdmin sees all eight navigation items and overview dashboard
      Given Elena is signed in as the sole SuperAdmin
      When Elena opens the Auth Service Admin Portal
      Then the sidebar displays Overview, Platform Ownership, Tenants, Members, Security, Vault, Audit Log, and Alerts
      And Overview shows four KPI cards, sign-in chart, dynamic method share, and recent tenants table

    Scenario: SuperAdmin opens the invite member modal with zero debug tabs
      Given Elena is signed in as the sole SuperAdmin
      When Elena opens Members and selects Invite member
      Then the Members view shows zero debug tabs
      And the invite member modal displays email, role selector, assigned tenant checkboxes, and permission checkboxes

    Scenario: SuperAdmin views platform ownership without exposing setup secrets
      Given Elena is signed in as the sole SuperAdmin
      When Elena opens Platform Ownership
      Then the page displays the immutable SuperAdmin email, lock status, and instance identifier
      And the page never prints or pre-fills setup secrets

    Scenario: SuperAdmin views tenants, audit log, and alerts
      Given Elena is signed in as the sole SuperAdmin
      When Elena inspects Tenants, Audit Log, and Alerts
      Then Tenants lists tenants with owner, member count, enabled method count, apps, and Create tenant button
      And Audit Log shows chronological events with UTC timestamps
      And Alerts lists operational notices with acknowledge controls and unread count sync

  Rule: SuperAdmin Security Panel 1 configures Platform Admin sign-in with Platform Vault

    Scenario: SuperAdmin Security Panel 1 locks Passkeys on and starts optional methods off
      Given Elena is signed in as the sole SuperAdmin
      When Elena opens Security Panel 1 for Platform Admin Sign-In
      Then Passkeys stays locked Always on
      And all six optional sign-in methods start off

    Scenario: SuperAdmin configures a platform social provider in the write-only modal
      Given Elena is signed in as the sole SuperAdmin on Security Panel 1
      When Elena enables Google and submits the Provider Setup Modal with client ID and secret
      Then the modal displays a read-only Authorized Redirect URI with copy, client ID, masked write-only client secret, and requested scopes
      And the modal clears the client secret input immediately after save
      And the Platform Vault records the Google credential as configured with a masked value
      And Google switches on for Platform Admin Sign-In

    Scenario: SuperAdmin Security shows Invite only registration and copyable OIDC endpoints
      Given Elena is signed in as the sole SuperAdmin
      When Elena opens Security
      Then Registration policy defaults to Invite only with public self-registration off
      And the OIDC Discovery and JWKS card provides copy actions for issuer, discovery URL, and JWKS endpoint

  Rule: SuperAdmin Security Panel 2 controls tenant methods and open registration allowance

    Scenario: SuperAdmin toggles allowed methods for tenants without requiring social credentials
      Given Elena is signed in as the sole SuperAdmin on Security Panel 2
      When Elena opens Allowed Methods for Tenants and toggles Google on
      Then Passkeys stays locked Always on
      And Panel 2 displays zero credential inputs or Configure buttons
      And Google becomes allowed for tenants with no credential prompt

    Scenario: SuperAdmin Security Panel 2 allows tenants to opt into open registration
      Given Elena is signed in as the sole SuperAdmin on Security Panel 2
      When Elena enables tenant open registration allowance in Panel 2
      Then tenants can opt into open public registration while defaulting to invite_only
      And platform admin registration stays invite_only

  Rule: SuperAdmin Vault inspects Platform Vault and every Tenant Vault without raw secrets

    Scenario: SuperAdmin inspects Platform Vault and Tenant Vaults with masked values only
      Given Elena is signed in as the sole SuperAdmin
      And Platform Vault and Northwind Labs Vault store configured secrets
      When Elena opens Vault and switches between Platform Vault and Northwind Labs Vault
      Then each row shows key name, category pill, masked value, UTC timestamp, status pill, Rotate, and Delete
      And the screen never displays any raw secret value

    Scenario: Deleting a social provider secret in Platform Vault disables that provider in Security
      Given Google is configured and enabled in Platform Admin Sign-In
      And Elena is on Vault viewing Platform Vault
      When Elena deletes the Google client secret row
      Then Platform Vault removes the Google credential row
      And Security Panel 1 marks Google unconfigured and disabled

  Rule: DelegatedAdmin sees scoped full-width views and vault access only when granted

    Scenario: DelegatedAdmin sees full-width Overview with no Boundary summary sidebar
      Given Marcus is signed in as a DelegatedAdmin for Northwind Labs and Harbor Freight Data without vault scope
      When Marcus opens the Auth Service Admin Portal
      Then the sidebar shows Overview, My Tenants, Members, Audit Log, Alerts, and Access Scope only
      And Overview renders full-width with no Boundary summary sidebar
      And the sidebar hides Platform Ownership, Security, and Vault

    Scenario: DelegatedAdmin sees only assigned tenants and scoped member invitations
      Given Marcus is assigned to Northwind Labs and Harbor Freight Data
      And Meridian Cloud is unassigned
      When Marcus opens My Tenants and opens the Invite member modal in Members
      Then My Tenants lists Northwind Labs and Harbor Freight Data only
      And My Tenants hides Meridian Cloud
      And the Invite member tenant selector lists only assigned tenants and only Member or Admin roles

    Scenario: DelegatedAdmin views scoped Audit Log, Alerts, and read-only Access Scope
      Given Marcus is signed in as a DelegatedAdmin for Northwind Labs and Harbor Freight Data
      When Marcus inspects Audit Log, Alerts, and Access Scope
      Then Audit Log and Alerts include only records from assigned tenants
      And Access Scope lists granted capabilities and restricted platform controls read-only

    Scenario: DelegatedAdmin with vault access inspects assigned tenant vaults only
      Given Marcus is signed in as a DelegatedAdmin for Northwind Labs and Harbor Freight Data with vault scope
      And Platform Vault, Northwind Labs Vault, and Meridian Cloud Vault store secrets
      When Marcus opens Vault
      Then Vault displays Northwind Labs Vault and Harbor Freight Data Vault only with masked values
      And Vault hides Platform Vault and Meridian Cloud Vault

    Scenario: DelegatedAdmin without vault access cannot view any vault
      Given Marcus is signed in as a DelegatedAdmin without vault scope
      When Marcus attempts to open Vault directly
      Then the portal denies access and hides all vault data

    Scenario: DelegatedAdmin cannot reach Platform Ownership or Platform Vault
      Given Marcus is signed in as a DelegatedAdmin
      When Marcus attempts to open Platform Ownership or Platform Vault directly
      Then the portal denies access and hides all Platform Ownership and Platform Vault data
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| `open_admin_portal` | Query | A `SuperAdmin` or `DelegatedAdmin` opens the portal | Displays the role-specific sidebar and overview canvas. |
| `open_invite_member_modal` | Behaviour | An operator selects `+ Invite member` on `Members` | Opens the invitation modal scoped to allowed tenants and roles. |
| `configure_platform_social_provider` | Behaviour | `SuperAdmin` enables or edits a social provider in Panel 1 | Opens the write-only Provider Setup Modal and saves credentials to Platform Vault. |
| `toggle_allowed_tenant_method` | Behaviour | `SuperAdmin` toggles a method in Panel 2 | Updates the tenant method ceiling with zero credential inputs. |
| `toggle_tenant_open_registration_allowance` | Behaviour | `SuperAdmin` toggles tenant `open` registration in Panel 2 | Lets tenants opt into `open` while keeping `invite_only` as default. |
| `switch_vault_tab` | Query | `SuperAdmin` or vault-scoped `DelegatedAdmin` selects an allowed vault tab | Lists metadata and masked values only for the selected permitted vault. |
| `delete_platform_vault_secret` | Behaviour | `SuperAdmin` deletes a secret row in Platform Vault | Deletes the secret and marks any linked social provider unconfigured and disabled. |
| `open_restricted_platform_view` | Query | `DelegatedAdmin` tries to open an unauthorized platform or vault view | Denies access and returns zero restricted data. |

## Scope

**Inside.** `SuperAdmin` eight-page console, two-panel `Security`, tenant `open` registration toggle, and write-only Provider Setup Modal. Also covers role-scoped `Vault` inspection, `+ Invite member`, and `DelegatedAdmin` views.

**Outside.** Hosted sign-in screens, the Warm Stone Sheet Tenant Portal, raw secret retrieval, and developer debug tabs. Independent apps `tenantapp-one` and `tenantapp-two` keep separate `foundation_ui` and `ewe_ui` designs.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | `SuperAdmin` alone views `Platform Ownership`, `Security`, and `Platform Vault`. |
| L2 | Separation | Panel 1 manages platform sign-in credentials; Panel 2 manages tenant method and `open` registration allowances with zero credential inputs. |
| L3 | Security | Secret inputs stay write-only and clear immediately after save; vault views show masked values only. |
| L4 | Linkage | Deleting a social provider secret in Platform Vault marks that provider unconfigured and disabled in Security Panel 1. |
| L5 | Bound | `DelegatedAdmin` sees only assigned tenants and invites only `Member` or `Admin` roles inside those tenants. |
| L6 | Security | `DelegatedAdmin` sees `Vault` only when granted vault-access scope and only for assigned tenants. |
| L7 | Bound | Zero debug tabs appear in `Members` or any other portal screen. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | No raw secret value or setup secret ever displays in the portal after save. |
| I2 | `Passkeys` stays locked on in both Security Panel 1 and Security Panel 2. |
| I3 | Panel 2 never displays credential inputs or `Configure` buttons. |
| I4 | `DelegatedAdmin` `Overview` never renders a `Boundary summary` sidebar. |
| I5 | `DelegatedAdmin` never sees unassigned tenants, `Platform Ownership`, or `Platform Vault`. |
| I6 | A `DelegatedAdmin` without vault-access scope never sees any `Vault` navigation item or vault data. |

## Verification

This feature is verified through the executable specification and live browser checks defined in [core.md](../plans/technicals/01-auth-admin-portal-ui/core.md).
Each scenario maps one-to-one to a live test against the real local Cloudflare Worker harness and browser driver.
Visual output compares against [admin-dashboard-reference.jpg](../../../design/references/admin-dashboard-reference.jpg) and owner-approved desktop baselines.
