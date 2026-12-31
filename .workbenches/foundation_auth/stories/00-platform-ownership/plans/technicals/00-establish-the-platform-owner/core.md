# Technical plan: Establish the platform owner

Feature: [00-establish-the-platform-owner.md](../../../features/00-establish-the-platform-owner.md).
Story: [STORY.md](../../../STORY.md).
Workbench: [WORKBENCH.md](../../../../../WORKBENCH.md).
Feature matrix: [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).

## Scope

This plan covers Story `00-platform-ownership`, Feature `00-establish-the-platform-owner` inside `backends/foundation_auth`.
The implementation provides first-time platform setup and sole `SuperAdmin` ownership backed by `foundation_db::QueryStore`.
Platform routes, mail delivery, and client adapters stay outside the core service trait and connect through explicit ports.

## Runtime and technical decisions

| Area | Decision | Implementation |
| --- | --- | --- |
| Asynchronous runtime | Use `Valtron` for asynchronous tests (`#[valtron::test]`) and async-first service traits. | `OwnershipService` and `OwnershipSpec` in `story_00_ownership.rs` |
| Persistence | Store sole `SuperAdmin` linkage and setup tokens in Structured Query Language (SQL) tables via `QueryStore`. | `SqlOwnershipService<QS>` in `backends/foundation_auth/src/ownership.rs` |
| Side-effect injection | Read clock and entropy values from `foundation_context::Ctx` and `OwnershipConfig`. | `OwnershipConfig`, `UnavailableQueryStore`, and `EmailStub` |
| Startup secret rule | Validate the startup setup secret in memory without writing the secret, its hash, or a used flag to storage. | `SqlOwnershipService::start_setup` and `establish_owner` |
| Error handling | Define typed error variants with `derive_more::{Display, Error}`. | `SetupError` |

## Code layout

| Item | Path | Role |
| --- | --- | --- |
| Production module | `backends/foundation_auth/src/ownership.rs` | `UserId`, `Token`, `SetupStarted`, `SetupMail`, `OwnershipEstablished`, `SetupError`, `SetupState`, `Ownership`, `OwnershipConfig`, `OwnershipService`, `SqlOwnershipService` |
| Protocol driver | `backends/foundation_auth/tests/multitenancy/protocol_drivers.rs` | `SqlOwnershipProtocolDriver` |
| Test stubs | `backends/foundation_auth/tests/multitenancy/stubs.rs` | `EmailStub`, `UnavailableQueryStore` |
| Executable spec | `backends/foundation_auth/tests/multitenancy/story_00_ownership.rs` | `OwnershipDsl`, `SqlOwnershipFixture`, `OwnershipSpec` |
| Test binary entry | `backends/foundation_auth/tests/multitenancy_specs.rs` | Cargo target `multitenancy_specs` (`required-features = ["server-test"]`) |

## Executable specification

```text
acceptance-source: backends/foundation_auth/tests/multitenancy/story_00_ownership.rs
acceptance-package: foundation_auth
acceptance-target: multitenancy_specs
```

| Scenario | Rust test |
| --- | --- |
| Correct secret starts mailbox verification | `sql_ownership::correct_secret_starts_mailbox_verification` |
| Verified deployer becomes owner before any tenant exists | `sql_ownership::verified_deployer_becomes_owner_before_any_tenant_exists` |
| Incorrect secret leaves setup open | `sql_ownership::incorrect_secret_leaves_setup_open` |
| Incomplete verification leaves setup open | `sql_ownership::incomplete_verification_leaves_setup_open` |
| Existing owner blocks first-time setup | `sql_ownership::existing_owner_blocks_first_time_setup` |
| Unconfirmed ownership blocks first-time setup | `sql_ownership::unconfirmed_ownership_blocks_first_time_setup` |
| Concurrent claims establish one owner | `sql_ownership::concurrent_claims_establish_one_owner` |
| Setup stores no deployer secret or used flag | `sql_ownership::setup_stores_no_deployer_secret_or_used_flag` |

## Verification

Run the multi-tenancy executable specification suite with User Acceptance Testing (UAT) profile:

```bash
cargo test -p foundation_auth --profile uat --test multitenancy_specs --features server-test
```

Run Continuous Integration (CI) checks using [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).
