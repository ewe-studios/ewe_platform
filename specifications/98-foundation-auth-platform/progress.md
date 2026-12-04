# Specification progress

The [goal](GOAL.md) defines the login service instance, its tenants, and its apps.
The [release record](RELEASE.md) describes the agreed launch capability.

## Story records

- The provider establishes sole ownership of the instance before any tenant exists. [Instance ownership](stories/00-platform-ownership/STORY.md)
- A tenant administrator invites a person with a target role. The person accepts and completes sign-in setup to activate the invited role. The SuperAdmin appoints or transfers each tenant's sole TenantOwner. [Tenant membership](stories/02-company-access/STORY.md)
- A tenant app identifies the member. Access to a report depends on that tenant's permission for the account. [Tenant app access](stories/03-company-application-sign-in/STORY.md)

The tenant stories now record the sole TenantOwner lifecycle, the invitation target role, suspension, and ownership transfer. [Tenant ownership decisions](discovery/02-ownership-and-tenancy.md#establish-company-boundaries)

The 98 stories use `#[scenario]` for each executable specification test. A scenario names the role of a value; the test or the DSL chooses the concrete value. [Ownership feature](stories/00-platform-ownership/features/00-establish-the-platform-owner.md)

Every feature document separates production code from test code. Each document has a code layout table, a `src/` block, a protocol driver block under `tests/protocol_drivers/`, a `tests/protocol_drivers/mod.rs` block, and a `tests/` spec block. The story spec is generic over the protocol trait. The test actor names live in the protocol driver, not in the service trait.

Each feature document contains the business scenarios, the laws they check, and the expected results.
The [story map](stories/context-map.md) connects the actors and activities.

## Verification and research

The feature documents specify checks for the service. Passing the document checks establishes the structure of the specification.
The launch requires separate runtime evidence for the deployed service and an independent tenant application. [Runtime acceptance](discovery/05-runtime-acceptance.md)

The [discovery records](discovery/index.md) preserve earlier decisions about account boundaries, storage, runtime support, and public interfaces.

The executable examples use per-run aliases. External systems have a port in `src/` and a stub in `tests/stubs/`.

The six feature documents show concrete protocol drivers. Each driver owns its ready world and maps role names to aliases.

## Next

- Issue #1549 tracks the per-crate feature configuration. Each crate must run every feature flag. The configuration isolates features that fail together or are mutually exclusive. The current `[defaults]` setting runs every combination for every package.
