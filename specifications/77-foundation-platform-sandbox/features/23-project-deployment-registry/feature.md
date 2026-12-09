---
feature: "23. Register project deployments through a library"
status: "implemented and verified"
depends_on: "Feature 22 project deployment task"
---

# Register project deployments through a library

## Goal and glossary

A project owner can register, review, deploy, and update several named Cloudflare sandbox control planes.
An application can perform the same operations through the public Rust library in `foundation_sandbox`.

- A control plane is the Worker that accepts sandbox commands for one deployment.
- A deployment registry stores project deployment definitions and their last confirmed provider state.
- A deployment key contains a project identifier and a deployment name.
- A revision identifies a version of one registry record.
- A Durable Object is a Cloudflare component that stores state for a named instance.

## Project setup

Provide a project template that creates a deploy task using the existing task system.
Expose template generation through the public library and the sandbox command.
The generated task accepts a deployment name and calls the public deployment service.
Reuse the project task on later registrations. Preserve project edits when setup runs again.
Keep Worker bindings, migrations, container choices, and workload settings in the project plan.
Use the Cloudflare provider from feature 22 to apply that plan.

## Public library boundary

The `foundation_sandbox` crate owns the public deployment service, registry interface, and deployment record types.
Expose these operations to native applications and Cloudflare Workers.
Build the file registry on the virtual filesystem (VFS) interface in `foundation_nativeapis`.
Inject `AsyncVfsFileSystem` for project file access. The native command supplies the host filesystem.
Build the database registry on `foundation_db`. The application supplies its database backend.
For SQLite in a Durable Object, use the existing `foundation_db` support behind its `do-sql` feature.
Keep provider-specific resource operations in `foundation_deployment_cloudflare`.

The caller supplies a registry, a deployment provider, its project plan, and its credential source.
Expose asynchronous operations to register, read, list, and deploy project deployments.
Registration saves intent before the first deploy and requires no provider credentials.
Resolve each control-plane address from the confirmed state for the requested deployment key.
Keep sandbox creation and the list of running guests in the selected control plane.

The registry interface supports creation, lookup by key, listing by project, and conditional updates by revision.
Return typed errors for missing records, duplicate registrations, revision conflicts, and storage failures.
The deployment service accesses records only through this interface.
The command supplies the filesystem implementation. A library caller can supply another implementation.
For example, a central Durable Object can supply a SQLite registry and manage several project Workers.
A PostgreSQL adapter can implement the same interface. Neither database requires changes to deployment logic.

```mermaid
flowchart LR
    Task[Project task] --> Service[Public deployment service]
    Central[Central deployment Worker] --> Service
    Service --> Registry[Registry interface]
    Registry --> Files[Project files]
    Registry --> Database[Application database]
    Service --> Provider[Cloudflare provider]
    Provider --> Project[Named project Worker]
```

Each caller supplies one registry implementation to the same deployment service.

## Files and confirmed state

The filesystem registry stores each deployment under the project root in `deploy/cf/sandboxes/{name}/`.
Use Tom's Obvious, Minimal Language (TOML) for both files.

| File | Contents |
|---|---|
| `deployment.toml` | Project and deployment names, target account identifier, Worker name, container application name, and project plan reference |
| `state.toml` | Last confirmed definition revision, provider resource identifiers, Worker address, and provider deployment identifier when available |

Create the definition on registration. Write confirmed state after provider verification.
Read credentials at execution time. Exclude secret values from both files, diagnostics, and task output.
Validate names before resolving paths. Scope project records to their project root.
Use atomic file replacement and revision checks. Preserve the last confirmed state after a failed deployment.
Report partial provider changes. On retry, reconcile the same named resources before recording success.
Serialize deployments per key or use equivalent concurrency control across the provider operation.
Independent deployment keys can progress separately.
Cloudflare tags are optional. Registry lookup works without a tag search.

## Acceptance scenarios

```gherkin
Scenario: A project registers two deployments
  Given a project with a generated deploy task
  When the owner registers preview and production
  Then each name has its own definition under deploy/cf/sandboxes
  And Git can track both definitions before either Worker exists
  And a second setup preserves the edited project task

Scenario: The project deploys through its generated task
  Given two registered definitions with distinct Worker and container names
  When the owner deploys both names through the generated task
  Then each record contains its verified Worker address
  And each control plane lists only its own test sandbox
  And updating preview preserves the production resources and record

Scenario: A database caller uses the same service
  Given a caller with a database registry and no project directory
  When it registers, lists, and deploys a named project
  Then it uses the same public operations as the filesystem caller
  And it retrieves the selected control-plane address from the database
  And it creates no deployment files

Scenario: A provider changes a resource before verification fails
  Given an existing confirmed deployment
  When the next deployment fails verification
  Then the registry retains the previous confirmed state
  And a retry reconciles the named resources without creating duplicates

Scenario: Two callers update the same revision
  Given two callers with the same record revision
  When one caller updates the record first
  Then the second caller receives a conflict
  And the second caller cannot overwrite the confirmed update
```

## Delivery and evidence

1. Add the public registry contract, deployment operations, and filesystem adapter.
2. Generate the project task and connect the command to the public entry points.
3. Run the same registry contract checks against the VFS adapter and a database adapter backed by `foundation_db`.
4. Test missing records, duplicate names, interrupted writes, unsafe names, secret exclusion, and concurrent deployment attempts.
5. Verify project isolation with two live preview deployments and record cleanup for both.
6. Record the exact tested revision and verification results before marking this feature complete.

## Deployment setting for sandbox Durable Object placement

Status: owner-approved and verified on Linux, macOS, and Cloudflare.

A project can request a region for each new sandbox Durable Object.
Cloudflare considers the hint on the first lookup. Cloudflare selects the container location separately.

```toml
# Optional field in deployment.toml
durable_object_location_hint = "apac-se"
```

- Add an optional typed field to the public deployment definition in `foundation_sandbox`.
- Accept the documented Cloudflare hints. Reject unknown values before provider changes.
- Preserve definitions without this field in both the file registry and the database registry.
- Let the generated task and the command register or update this field for a named deployment.
- Pass the configured value to the Worker through a deployment binding.
- Share the sandbox lookup helper between the authenticated Worker and the interactive demo.
- Apply the hint on the first lookup for each new sandbox. Preserve the existing instance name for later calls.
- Configure the sandbox demo example with `apac-se`. Leave the library default unset.

```gherkin
Scenario: A project requests a Southeast Asia location for new sandbox objects
  Given a deployment definition with durable_object_location_hint set to "apac-se"
  When the project deploys its Worker
  Then the Worker receives "apac-se" from its deployment configuration
  And both creation paths pass that hint on the first sandbox object lookup

Scenario: Existing deployments keep their current behavior
  Given a stored definition without a location hint
  When the project deploys and creates a sandbox
  Then the Worker uses the default object lookup
  And existing sandbox identifiers still reach their original objects

Scenario: A project supplies an unsupported location
  When the owner sets an unknown hint
  Then validation reports the invalid value before deployment
```

Test both registry formats, task arguments, provider bindings, and runtime lookup options.
Verify a live preview can create and use a sandbox with the hint.
Record the configured hint separately from any observed container location.

## Generic Cloudflare project example

Use the existing project registry and Cloudflare provider to deploy two small Linux workloads.
Use one Worker bundle and two distinct named deployments.
Each workload uses its Sandboxfile to add a program to a native ext4 image.
Read that program from the ext4 image and check its type and mode.
Use a shared Dockerfile to package the extracted program and sandbox slave in a Linux AMD64 image.
This step copies one known file. The container image has its own base and sandbox slave entry point.
Use a separate sandbox token for each named deployment. The programs need no model service or keys.

```gherkin
Scenario: Two named Cloudflare deployments run different programs
  Given a generic sandbox Worker bundle and two Linux AMD64 workload images
  And the project registry has a definition and a separate sandbox token for each workload
  When the operator deploys both names through the project task
  And creates a container and executes the workload program at each confirmed address
  Then each program prints its own expected text
  And each deployment lists only its own sandbox
  And stopping each sandbox and removing the disposable previews leaves no preview resources
```
