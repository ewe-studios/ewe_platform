# Company account identity

OpenID Connect lets an application verify the account that signed in. The issuer is the service that confirms the account and signs an identity statement. The reporting application checks that statement before it starts its own session. [OpenID Connect baseline](00-openid-login-system.md)

| Scenarios | Discovery evidence |
| --- | --- |
| [Return after an email change, continue after expiry, or refuse sign-in when identity cannot be confirmed](../features/00-application-sign-in.feature) | A stable provider account identifier maps to Alex’s local Acme account when the email address changes. An expired sign-in requires new proof. The application checks the signed result before allowing access to reports. [Preserve sign-in identity](../../../discovery/03-login-and-membership.md#preserve-sign-in-identity) · [What the system must support](00-openid-login-system.md#what-the-system-must-support) |
| [Ask for access to Beta or try an unlinked method that reports the Acme email address](../features/01-company-account-boundaries.feature) | A company session identifies a local user in one company. A matching email address grants no account link. Adding a method requires proof through an existing method. [Company boundaries](../../../discovery/02-ownership-and-tenancy.md#establish-company-boundaries) · [Preserve sign-in identity](../../../discovery/03-login-and-membership.md#preserve-sign-in-identity) |

The current callback can look up users by verified email. A separate service can store links between provider account identifiers and local users. The callback does not use that service. [Repository observations](../../../discovery/03-login-and-membership.md#repository-observations)

A complete result requires an independent application to discover the issuer, check the signed identity statement, and start its Acme session. It must also refuse an identity from another company. The source review records no passing result for this full journey. [What counts as proof](00-openid-login-system.md#what-counts-as-proof)
