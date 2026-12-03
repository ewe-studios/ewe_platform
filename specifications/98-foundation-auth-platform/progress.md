# Specification progress

The [goal](GOAL.md) defines the login service instance, its tenants, and its apps.
The [release record](RELEASE.md) describes the agreed launch capability.

## Story records

- The provider establishes sole ownership of the instance before any tenant exists. [Instance ownership](stories/00-platform-ownership/STORY.md)
- A tenant administrator invites a person. The person accepts and completes sign-in setup to activate an ordinary tenant account. [Tenant membership](stories/02-company-access/STORY.md)
- A tenant app identifies the member. Access to a report depends on that tenant's permission for the account. [Tenant app access](stories/03-company-application-sign-in/STORY.md)

Each feature document contains the business scenarios, the laws they check, and the expected results.
The [story map](stories/context-map.md) connects the actors and activities.

## Verification and research

The feature documents specify checks for the service. Passing the document checks establishes the structure of the specification.
The launch requires separate runtime evidence for the deployed service and an independent tenant application. [Runtime acceptance](discovery/05-runtime-acceptance.md)

The [discovery records](discovery/index.md) preserve earlier decisions about account boundaries, storage, runtime support, and public interfaces.
