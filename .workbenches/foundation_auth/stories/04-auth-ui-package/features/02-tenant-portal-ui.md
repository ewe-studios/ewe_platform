# Feature: Tenant Portal UI

## Glossary

- **Identifier (ID):** A unique value that names a tenant, client application, or instance.
- **Key Performance Indicator (KPI):** A summary metric card shown on a workspace sheet.
- **OpenID Connect (OIDC):** The identity protocol that signs users into connected applications.
- **Uniform Resource Identifier (URI):** A formatted address string such as the authorized redirect address.
- **User Interface (UI):** The screens, navigation rail, modals, and controls presented in a browser.
- **Web Authentication (WebAuthn):** The browser standard that creates and checks device passkeys.

## Context

The Tenant Portal UI serves a `TenantOwner` or tenant `Administrator` in the **Warm Stone Sheet** design.
It follows [04-tenant-portal-stone/design.md](../../../design/screens/pages/04-tenant-portal-stone/design.md) and [prototype.html](../../../design/screens/pages/04-tenant-portal-stone/prototype.html).
Two owner references bind its layout and tone:
[tenant-portal-inspiration.jpg](../../../design/references/tenant-portal-inspiration.jpg) and [tenant-portal-inspiration-overview.jpg](../../../design/references/tenant-portal-inspiration-overview.jpg).

The warm alabaster left rail pairs with an inset white sheet aligned on the same top plane.
The navigation provides eight pages: `Overview`, `Alerts`, `Members`, `Applications`, `Security` (`Sign-In Methods`, `Access Rules`), `Audit Log`, and `Settings`.
`Overview` shows zero header buttons and opens with a greeting, date, two KPI cards, and the `Sign-In Performance` chart.

Direct `Vault` browsing is hidden from `TenantOwner`, tenant `Administrator`, and `OrdinaryMember`.
Only `SuperAdmin` and vault-scoped `DelegatedAdmin` operators can browse vaults.
`Sign-In Methods` shows `Passkeys` always on and lists only optional methods allowed by the `SuperAdmin` ceiling.
Enabling an allowed social provider opens the write-only Provider Setup Modal on `Sign-In Methods`.
That modal saves credentials write-only into the tenant's backend vault without exposing a `Vault` browsing page.

Registration defaults to `invite_only`.
When `SuperAdmin` allows `open` public registration, the tenant can switch between `invite_only` and `open` in `Sign-In Methods` or `Settings`.

## Scenarios

```gherkin
Feature: Tenant Portal UI

  Rule: TenantOwner and Administrator see the eight-page Warm Stone Sheet portal without Vault

    Scenario: TenantOwner opens the Warm Stone Sheet Tenant Portal navigation and Overview
      Given Marcus is signed in as the TenantOwner of Northwind Labs
      When Marcus opens the Tenant Portal
      Then the sidebar shows Overview, Alerts, Members, Applications, Security with Sign-In Methods, Access Rules, Audit Log, and Settings
      And the sidebar hides any Vault navigation item
      And the sidebar and inset white sheet align on the same top plane
      And Overview shows greeting, date, two KPI cards, Sign-In Performance chart, and zero header buttons

    Scenario: Tenant Administrator navigates Applications, Access Rules, Alerts, and Settings
      Given Dana is signed in as an Administrator of Northwind Labs
      When Dana opens Applications, Access Rules, Alerts, and Settings
      Then Applications lists tenantapp-one and tenantapp-two with flow types and user counts
      And Access Rules lists the enforced tenant rules
      And Alerts allows acknowledging tenant notices
      And Settings displays workspace name, slug, owner, and registration posture

  Rule: Sign-In Methods shows Passkeys always on and hides disallowed methods

    Scenario: Sign-In Methods shows only methods allowed by SuperAdmin
      Given SuperAdmin allows Passkeys and Google only for tenants
      And SuperAdmin disallows Password, Email Magic Link, Email 6-Digit Code, Facebook, and X
      When Marcus opens Sign-In Methods in the Northwind Labs Tenant Portal
      Then Passkeys stays locked Always on
      And Google appears as an available method
      And Password, Email Magic Link, Email 6-Digit Code, Facebook, and X are completely hidden

    Scenario: Sign-In Methods shows Passkeys only when SuperAdmin disables all optional methods
      Given SuperAdmin allows Passkeys only for tenants
      When Marcus opens Sign-In Methods in the Northwind Labs Tenant Portal
      Then Passkeys stays locked Always on
      And all six optional sign-in methods are completely hidden

  Rule: Tenants choose invite_only or open registration only when SuperAdmin allows it

    Scenario: TenantOwner enables open public registration when SuperAdmin allows it
      Given SuperAdmin allows tenants to opt into open registration
      And Northwind Labs defaults to invite_only registration
      When Marcus enables open public registration in Sign-In Methods or Settings
      Then Northwind Labs saves open public registration posture
      And Settings displays open public registration for Northwind Labs

    Scenario: Tenant Portal hides open registration toggle when SuperAdmin enforces invite_only
      Given SuperAdmin enforces invite_only registration for all tenants
      When Marcus opens Sign-In Methods and Settings in the Northwind Labs Tenant Portal
      Then the portal displays invite_only posture as read-only
      And the portal hides the open registration toggle

  Rule: Allowed social providers save write-only credentials without exposing a Vault page

    Scenario: Enabling an allowed social provider writes credentials via the modal without a Vault page
      Given SuperAdmin allows Google for tenants
      And Marcus is on Sign-In Methods in the Northwind Labs Tenant Portal
      When Marcus enables Google and submits the tenant Provider Setup Modal with client ID and secret
      Then the modal shows a copyable Authorized Redirect URI, client ID, write-only client secret, and requested scopes
      And the modal clears the client secret input immediately after save
      And the modal saves Google credentials write-only to the backend without showing a Vault page
      And Google becomes enabled for Northwind Labs

    Scenario: Removing provider credentials in the Provider Setup Modal disables that provider
      Given Google is configured and enabled in Northwind Labs
      And Marcus opens the Google Provider Setup Modal on Sign-In Methods
      When Marcus selects Remove credentials and confirms
      Then the backend removes the Google credentials write-only
      And Sign-In Methods marks Google unconfigured and disabled

  Rule: Vault browsing stays hidden and denied for tenant roles and ordinary members

    Scenario: Tenant Portal hides and denies Vault access for TenantOwner, Administrator, and OrdinaryMember
      Given Marcus is a TenantOwner, Dana is an Administrator, and Lee is an OrdinaryMember in Northwind Labs
      When each user inspects navigation or requests Vault directly
      Then the sidebar hides Vault for all three roles
      And direct Vault requests are denied with zero vault data returned

  Rule: Tenant Members lists members and invites new company members via modal

    Scenario: TenantOwner lists members, filters rows, and invites a new company member
      Given Marcus is signed in as the TenantOwner of Northwind Labs
      When Marcus opens Members, applies a status filter, and submits the Invite member modal
      Then Members shows the filtered member rows with count pill and revoke actions
      And the Invite member modal sends an invitation for the new Northwind Labs member
      And the invited member appears as a pending invitation in Northwind Labs
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| `open_tenant_portal` | Query | A `TenantOwner` or tenant `Administrator` opens the portal | Displays the eight-page Warm Stone Sheet sidebar with no `Vault` item. |
| `open_sign_in_methods` | Query | The operator opens `Security` then `Sign-In Methods` | Shows `Passkeys` always on and only methods permitted by `SuperAdmin`. |
| `set_tenant_registration_policy` | Behaviour | The operator switches `invite_only` to `open` when allowed | Updates the active tenant's registration posture. |
| `configure_tenant_social_provider` | Behaviour | The operator enables an allowed social provider | Opens the write-only Provider Setup Modal and saves credentials to the backend tenant vault. |
| `remove_tenant_social_provider` | Behaviour | The operator removes credentials in the Provider Setup Modal | Removes the stored credentials and marks the provider unconfigured and disabled. |
| `request_vault_view` | Query | A `TenantOwner`, `Administrator`, or `OrdinaryMember` requests `Vault` | Denies access and returns zero vault data. |
| `invite_company_member` | Behaviour | The operator submits the `+ Invite member` modal | Issues a pending invitation inside the active tenant only. |

## Scope

**Inside.** Eight-page Warm Stone Sheet Tenant Portal, policy-filtered `Sign-In Methods`, registration toggle, and write-only Provider Setup Modal. Also covers `Members`, `Applications`, `Access Rules`, `Audit Log`, `Alerts`, and `Settings`.

**Outside.** Direct `Vault` browsing, `Platform Vault`, other tenants' vaults, `SuperAdmin` ceiling edits, and hosted sign-in screens. Independent apps `tenantapp-one` and `tenantapp-two` keep separate `foundation_ui` and `ewe_ui` designs.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Only a `TenantOwner` or tenant `Administrator` accesses the tenant's Warm Stone Sheet portal. |
| L2 | Bound | `Passkeys` stays locked on and every method disallowed by `SuperAdmin` stays hidden. |
| L3 | Bound | A tenant can enable `open` public registration only when `SuperAdmin` permits it; `invite_only` is the default. |
| L4 | Security | Social provider credentials save write-only into the backend tenant vault and clear immediately after save. |
| L5 | Isolation | `TenantOwner`, tenant `Administrator`, and `OrdinaryMember` never view or browse any `Vault` page or vault items. |
| L6 | Linkage | Removing credentials in the Provider Setup Modal marks that provider unconfigured and disabled in `Sign-In Methods`. |
| L7 | Bound | `Members` invitations belong strictly to the active tenant. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Disallowed sign-in methods never appear in Tenant Portal `Sign-In Methods`. |
| I2 | Raw secret values never display in the tenant Provider Setup Modal. |
| I3 | No `Vault` navigation item or vault item list appears for `TenantOwner`, `Administrator`, or `OrdinaryMember`. |
| I4 | The `open` registration toggle never appears when `SuperAdmin` enforces `invite_only`. |
| I5 | The `Overview` sheet contains zero header buttons and aligns flush with the left sidebar. |
| I6 | Every member row and invitation in `Members` belongs strictly to the active tenant. |

## Verification

This feature is verified through the executable specification and live browser checks defined in [core.md](../plans/technicals/02-tenant-portal-ui/core.md).
Each scenario maps one-to-one to a live test against the real local Cloudflare Worker harness and browser driver.
Visual output compares against [tenant-portal-inspiration.jpg](../../../design/references/tenant-portal-inspiration.jpg), [tenant-portal-inspiration-overview.jpg](../../../design/references/tenant-portal-inspiration-overview.jpg), and owner-approved desktop baselines.
