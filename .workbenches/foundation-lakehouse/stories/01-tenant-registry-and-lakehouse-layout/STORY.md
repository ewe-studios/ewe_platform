---
id: story-01
status: draft
release: 01-core-lakehouse-foundations
depends-on: [task-01]
---

# 01 - Tenant registry and lakehouse layout

## Context

- **Tenant:** An isolated customer account with its own storage prefix, configuration, limits, and retention rules.
- **Application (`app`):** One product or service owned by a tenant.
- **Purpose:** One domain data product inside an application, such as `analytics`, `ads`, `sales`, or `traces`.
- **Central Tenant Registry:** A read-mostly configuration store loaded by workers at startup and refreshed on updates.
- **Medallion zones:** One-way data stages moving from `landing` to `bronze` to `silver` to `gold` (`rollups` and `marts`).

## Rust runtime

Unconfirmed

## Outcome

Linked want in [GOAL.md](../../GOAL.md): register every tenant with an initial schema, configurable limits, retention rules, and global or region-scoped Medallion directories.

- **Person:** Platform operator and tenant onboarding service.
- **Situation:** A new tenant or application joins the lakehouse with specific domain purposes, retention needs, and optional regional residency requirements.
- **Desired outcome:** Every worker resolves the tenant's configuration, quotas, encryption settings, and object-storage prefix deterministically with strict tenant isolation.

## Settled decisions

- Store tenant definitions in a pluggable **Central Tenant Registry** behind a trait.
- Require an initial event schema at tenant onboarding and allow configurable `max_promoted_columns` (for example, `128`).
- Support two directory variants via tenant configuration:
  - Variant A (Global): `tenants/{tenant_id}/apps/{app_id}/{purpose}/...`
  - Variant B (Region-scoped): `regions/{region}/tenants/{tenant_id}/apps/{app_id}/{purpose}/...`
- Keep `meta/`, `iceberg/`, and `filters/` at the `{purpose}` root outside date folders so date-based retention never expires metadata.
- Keep `rollups/{hourly,daily,monthly}/` and `marts/{mart_name}/` explicitly inside `gold/`, with monthly or yearly folders for compact files.
- Configure per-tenant retention settings: `dedupe_window_hours`, `raw_retention_days`, `rollup_retention_days`, and optional `cold_tier_after_days`.
- Separate write-only ingestion keys, read query tokens, and admin deletion keys using strict role-based access control (RBAC) and prefix isolation.

## Candidate features for refinement

1. `01-central-tenant-registry`: Register, update, and cache tenant records, initial schemas, limits, durability mode, and retention rules.
2. `02-medallion-prefix-resolver`: Resolve Variant A (global) and Variant B (region-scoped) prefixes and enforce zone lifecycle separation.
3. `03-tenant-access-and-quotas`: Enforce per-tenant RBAC scopes, ingestion rate limits, and storage backpressure thresholds.

## Research

- [01 - Lakehouse zones and directory layout](research/01-lakehouse-zones-and-directory-layout.md)

## Checks

| Check | Trigger | Status |
| --- | --- | --- |
| 02-docs | after-feature | pending |
| 03-scenario-parity | after-feature | pending |
| 06-spec-lock | after-feature | pending |
| 10-stack-rust | after-story | pending |
