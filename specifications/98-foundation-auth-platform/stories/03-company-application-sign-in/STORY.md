# Sign in to a company application

Alex wants to open a report in Acme’s reporting application. The application needs to know which Acme account signs in.

## Before this story

Alex belongs to Acme and has a linked sign-in method. Acme permits Alex to read the report. [Give people access to their company](../02-company-access/STORY.md)

## What happens

1. Alex requests an Acme report in the reporting application.
2. Alex signs in with a method already linked to the Acme account.
3. The application confirms that the sign-in identifies Alex’s Acme account.
4. The application signs Alex in and opens the report that Acme permits Alex to read.

## Requests and results

| Actor | Request | What the request needs | Result and meaning |
| --- | --- | --- | --- |
| Acme member | Sign in to the reporting application | Alex belongs to Acme and uses a linked sign-in method. | The application confirms Alex's Acme identity and signs Alex in. If confirmation fails, Alex stays signed out. |
| Signed-in Acme member | Read a report | Alex identifies the report. Acme checks whether the account may read it. | Alex receives the report only when Acme permits the request. Reading it changes no access rights. |

## Other outcomes

- If Alex’s Google email address changes, Alex can use the same linked Google account to return to the Acme account.
- If Alex’s Acme sign-in expires, Alex signs in again with a linked method and continues to the requested report.
- If the application cannot confirm Alex’s Acme account, Alex stays signed out and the report stays private.
- An unlinked method with the same email address gives Alex no access to the existing Acme account.
- Alex’s Acme sign-in grants no access to Beta. Each company requires its own membership.

## Scenarios and evidence

- [Sign in to a company application](features/00-application-sign-in.feature)
- [Keep company accounts separate](features/01-company-account-boundaries.feature)
- [OpenID Connect research](research/00-openid-login-system.md)
- [Company account identity research](research/01-company-account-identity.md)
- [Product goals for application identity](../../GOAL.md#application-identity)
