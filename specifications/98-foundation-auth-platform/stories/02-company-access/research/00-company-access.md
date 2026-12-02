# OpenID Connect and authorization for company applications

How can Acme recognise the same member across sign-in methods while keeping access to its reports under Acme's control?

Acme's applications can rely on Ewe to identify the member's company account. Each sign-in method then needs one link to that account.
Acme can change who may read a report without requiring anyone to change how they sign in.
This separation lets a product reuse its sign-in service while each company keeps its own access rules.

## How an application knows which account signed in

Authentication establishes which account a person controls. OpenID Connect defines how an application receives that result from a trusted sign-in service.
The standard calls that service the *issuer*. It calls the application that trusts the result the *relying party*.
The issuer can authenticate the person with a password or rely on an external provider.
The application can use the same identity checks in either case. [OpenID Connect overview](https://openid.net/specs/openid-connect-core-1_0.html#Overview)

In the authorization code flow, the issuer returns a short-lived code to the application.
The application exchanges the code for tokens. One result is an identity token, a signed statement about the sign-in.
The application checks the signature, issuer, intended recipient, and expiry. A statement for a different recipient cannot establish this application's session.
The *subject* identifies the account at the issuer. The issuer and subject together identify the account across sign-ins.
An email address can change while the account stays the same. [Code flow](https://openid.net/specs/openid-connect-core-1_0.html#CodeFlowAuth) · [Token validation](https://openid.net/specs/openid-connect-core-1_0.html#IDTokenValidation) · [Stable identifiers](https://openid.net/specs/openid-connect-core-1_0.html#ClaimStability)

## What authorization adds

OpenID Connect uses the OAuth 2.0 authorization framework. OAuth lets an application obtain limited access to a protected service.
An access token represents that grant. Its *scope* describes the extent of the access.
For example, an application can receive access to profile information so it can display the person's name.
That grant answers a question about the application's access to the profile. Acme still decides who may read each company report. [OAuth access tokens](https://www.rfc-editor.org/rfc/rfc6749#section-1.4) · [OpenID Connect profile information](https://openid.net/specs/openid-connect-core-1_0.html#ScopeClaims)

Company authorization answers a more specific question. May this account perform this action on this resource?
Cedar evaluates that question using policies, account and resource information, and relevant circumstances. The application enforces the decision.
Acme can permit a member to read its sales report and deny that same member permission to change it.
Both requests can come from the same authenticated account. [Cedar authorization](https://docs.cedarpolicy.com/auth/authorization.html)

## What this means for Ewe

When Alex chooses Google, Ewe relies on Google to identify the linked Google account.
When Alex returns to Acme's reporting application, that application relies on Ewe to identify Alex's Acme account.
These are two trust relationships. The product benefits because each application can trust Ewe as users choose different sign-in methods.
A change to Alex's Google email address should preserve the link to the same Acme account. [Platform goal](../../../GOAL.md) · [Account linking decisions](../../../discovery/03-login-and-membership.md#preserve-sign-in-identity)

Acme and Beta can use the same service. An Acme sign-in identifies Alex within Acme.
Beta requires its own membership. The central administration app also requires its own account access.
These boundaries come from the product's membership rules. OpenID Connect leaves the organisation of company accounts to the issuer.
Ewe still needs to specify how the issuer and subject identify each company account for its applications. [Company boundaries](../../../discovery/02-ownership-and-tenancy.md#establish-company-boundaries) · [Application sign-in research](../../03-company-application-sign-in/research/00-openid-login-system.md)

This distinction explains one condition in the application sign-in feature. Acme explicitly permits ordinary members to read reports.
Without that permission, Alex can sign in successfully and still receive a denial for the report.
The application must therefore establish Alex's company identity and enforce Acme's decision for that report. [Application sign-in feature](../../03-company-application-sign-in/features/00-application-sign-in.feature)

## What the current evidence supports

The current social callback can select a local user by the provider's verified email address.
A separate service can find the local user through a stored provider account identifier. The callback uses the email lookup.
This matters when an address changes. An email lookup alone cannot establish that the person holds the same linked Acme account.
[Callback lookup](../../../../../backends/foundation_auth/src/server/handlers/core.rs#L2468) · [Stored provider links](../../../../../backends/foundation_auth/src/server/services/provisioning_service.rs#L157)

The existing token code describes a local user and an application. The full company access result still needs a runtime check.
An independent application must verify Ewe's statement about Alex. Acme must permit the report request, and Beta must deny access without Beta membership. [Token claims](../../../../../backends/foundation_auth/src/server/services/token_service.rs#L72) · [Runtime acceptance](../../../discovery/05-runtime-acceptance.md)
