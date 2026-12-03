# Ownership and tenancy

## Glossary

| Term | Meaning |
| --- | --- |
| Deployer | The person or system that configures a new platform deployment. |
| Bootstrap | The first setup that establishes the platform owner. |
| SuperAdmin | The single owner account for one platform deployment. |
| Company Admin | A company role that permits selected administration operations within that company. |
| Company | One example of what a tenant can represent. |
| Tenant | A group of users and access rules that the provider manages separately within one login service instance. |
| Cedar | The policy language and evaluator that decides whether a principal can perform an action on a resource. |

## Owner decisions

### Establish the platform owner

- A fresh, available main database without a SuperAdmin record opens setup. An unavailable database does not open setup.
- The deployer signs in with a supported method and supplies the startup-only deployer secret.
- The platform sends a token to the configured owner's mailbox. The deployer verifies the mailbox by submitting the token.
- A transaction inserts the singleton SuperAdmin record and links it to the generated main `user_id`.
- The platform stores no deployer secret, secret hash, or separate used flag. The singleton record closes setup permanently for that database.
- After setup, the main AuthApp accepts new members only by invitation or explicit addition.

### Establish company boundaries

- The main database holds the directory of company entities. Each company has its own database.
- Provision the company database and a linked local owner record before activating the company.
- A registered subdomain selects the company before sign-in. Its public sign-in page grants no company access.
- A main user gets a linked company account only through explicit access. The link uses the stable main user identifier.
- A company can also have local users without a main account.
- Selecting a company issues a separate company session for the linked local user. The company uses local attributes for authorization.
- The platform's sole owner has a linked local record. A company administrator grant never gives SuperAdmin authority.
- Company roles use Cedar. Evaluate the local principal, action, and resource within the selected company.
- A Company Admin can invite ordinary members and view linked sign-in methods within their own company.
- Only the sole SuperAdmin can grant or revoke roles.

```mermaid
flowchart LR
    SignIn[Deployer signs in] --> Secret[Startup secret]
    Secret --> Mail[Owner mailbox proof]
    Mail --> Owner[Single SuperAdmin record]
    Directory[Main company directory] --> Company[Registered company]
    Platform[Main sign-in] --> Session[Linked company session]
    Company --> Session
    Session --> Database[(Company database)]
    Session --> Policy[Cedar decision with local attributes]
```

The diagram shows how the deployment establishes its owner and how a company session uses its local data boundary.

## Repository observations

- The current issuer stores a handler storage instance in its application context. Its route setup exposes issuer and user operations. It does not define a company selection layer or a SuperAdmin bootstrap route. [Issuer setup](../../../backends/foundation_auth/src/server/idp_server.rs#L166) · [Application context](../../../backends/foundation_auth/src/server/idp_server.rs#L236)
- The session service accepts a credential store and manages sessions for local users. The account session list handler returns an empty list. These paths provide starting points for storage and session work. [Session service](../../../backends/foundation_auth/src/server/services/session_service.rs#L35) · [Account session handler](../../../backends/foundation_auth/src/server/handlers/core.rs#L1639)
- The repository has a Cedar crate. The inspected issuer route setup does not apply company policy. [Cedar crate](../../../backends/foundation_cedar/Cargo.toml) · [Issuer route setup](../../../backends/foundation_auth/src/server/idp_server.rs#L166)
