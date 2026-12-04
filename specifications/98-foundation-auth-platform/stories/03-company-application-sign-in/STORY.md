# Sign in to a tenant app

## Context

An instance is one deployment of the login service. A tenant is a group of users and access rules that the instance manages separately.
A tenant can represent a product, a company, or a marketplace. Acme and Beta are separate tenants in this story.
A tenant app recognises the person who signs in through their account in that tenant. Acme's reporting app is one example.
The central administration app uses access to the instance. It is a separate app.
A linked sign-in method is a way to prove control of an existing tenant account.
A permission allows an account to carry out a specific action, such as reading a report.

## Product goals

- [Application identity](../../GOAL.md#application-identity)
- [Tenant member access](../../GOAL.md#tenant-member-access)
- [Separate apps](../../GOAL.md#separate-apps)

## Owner's outcome

As an application owner, I want my app to recognise the person who signs in and the tenant account they use.
As a member, I want to sign in to my tenant app so I can read the reports my tenant permits.

## Start

Acme's reporting app is ready for use. Alex has an Acme account and a linked sign-in method.
The [membership story](../02-company-access/STORY.md) explains how Alex joins Acme.

## Behaviours

- B1. Alex signs in to the Acme reporting app through the linked Acme account.
- B2. Alex reads a report when Acme grants the Acme account permission.
- B3. Alex returns to the same Acme account after the linked Google account's email address changes.
- B4. Alex needs to sign in again to read a report after the earlier sign-in expires.
- B5. Alex returns to the existing Acme account after an expired sign-in with no pending report request.
- B6. Alex stays signed out when the app cannot confirm the Acme account.
- B7. Alex cannot read a report without permission, even with a valid Acme sign-in.
- B8. Alex cannot enter Beta with an Acme sign-in and no membership in Beta.
- B9. Alex cannot enter an existing Acme account through an unlinked method that reports the same email address.
- B10. Alex cannot enter the central administration app with an Acme sign-in and no access to the instance.
- B11. Alex continues to the requested report after signing in again with a pending report request.

## Examples

### Use Acme's reporting app

1. Alex signs in with a method linked to the Acme account.
2. The reporting app recognises Alex's Acme account.
3. Alex asks to read the sales report.
4. The app shows the sales report that Acme permits Alex to read.

### Ask for a report without permission

1. Alex asks to read the payroll report while signed in to Acme.
2. The app denies the request because Acme grants Alex no permission to read that report.

### Read a report without changing permissions

1. Alex signs in and reads the sales report that Acme permits.
2. Acme still permits the sales report and still denies the payroll report.

### Return after an expired sign-in

1. Alex's Acme sign-in expires.
2. Without a pending report request, Alex signs in again. The app recognises Alex's existing Acme account and opens no report.
3. With a pending sales report request, Alex signs in again. The app recognises Alex's existing Acme account and opens the sales report.

## Entities and aggregates

| Entity | Meaning |
|---|---|
| Tenant account | The account that represents a member within one tenant. |
| Sign-in link | The relation between a sign-in method and an existing account. |
| App session | The app's record of signed-in access for one account in one tenant. |
| Report permission | The tenant's decision about whether an account may read a report. |

The tenant app uses the account and the sign-in link to establish an app session.
The report request uses the session and the report permission to decide whether the member may read the report.

## End

The app recognises Alex's Acme account and gives Alex access to the permitted report.
If Acme denies report permission, Alex stays signed in and the report stays private.

## Authority and boundaries

Acme decides what Alex may do through the Acme account.
Beta uses its own membership rules. The central administration app uses access to the instance.
Reading a report changes no access rights.

## Features and evidence

- [Sign in to a tenant app](features/00-application-sign-in.md)
- [Keep tenant accounts separate](features/01-company-account-boundaries.md)
- [OpenID Connect research](research/00-openid-login-system.md)
- [Company account identity research](research/01-company-account-identity.md)
