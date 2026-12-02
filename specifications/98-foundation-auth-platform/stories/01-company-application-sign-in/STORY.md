# Sign in to a company application

Alex belongs to Acme and uses its reporting application.
The application confirms Alex’s Acme identity before it starts a session.
Alex can return to the same Acme account when Google changes Alex’s email address.
If sign-in expires, Alex can sign in again and continue to the report.
The application keeps the reports private when it cannot confirm Alex’s Acme identity.

## Product wants

- [Members use applications within their tenant](../../GOAL.md#tenant-member-access)
- [Users choose a sign-in method](../../GOAL.md#sign-in-methods)
- [Applications recognize the person and tenant account](../../GOAL.md#application-identity)

## Scenarios and evidence

- [Sign in to a company application](features/00-application-sign-in.feature)
- [Keep my company account separate](features/01-company-account-boundaries.feature)
- [OpenID Connect research](research/00-openid-login-system.md)
- [Company account identity research](research/01-company-account-identity.md)
- [Start with the company access story](../00-platform-goal/STORY.md)
