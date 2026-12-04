# Releases

## 01 — Sign-in and access for a product

The provider can launch a product with one login service, one web sign-in app, and one web administration app.
A tenant member can use a linked sign-in method. A tenant app can identify that member and enforce the tenant's access rules.

| Story | Capability at launch |
| --- | --- |
| [Establish instance ownership](stories/00-platform-ownership/STORY.md) | The provider claims the instance once and becomes its sole SuperAdmin. |
| [Manage tenant membership](stories/02-company-access/STORY.md) | An authorised administrator invites a person. The recipient activates a tenant account with the invited role. |
| [Use a tenant app](stories/03-company-application-sign-in/STORY.md) | A tenant app recognises the member and grants access to a resource only with permission. |

## Evidence required for release

The same business scenarios apply across supported ways of reaching the service.
The deployed service must complete password and provider sign-in, preserve pending sign-in across restart, and enforce tenant permissions.
An independent application must verify the signed identity for its tenant. A repeated authorization code exchange must fail.
These are release requirements. The research records no passing result for the complete flow. [Runtime acceptance](discovery/05-runtime-acceptance.md)
