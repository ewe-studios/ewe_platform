# Sign-in and membership

## Glossary

| Term | Meaning |
| --- | --- |
| Upstream provider | An external service that authenticates a person and supplies proof of identity. |
| Provider subject | The account identifier that an upstream provider assigns to a person. |
| Plus-addressed alias | An email address with a plus sign and a tag before the domain. |
| Invitation | A company offer to grant membership to a recipient. |
| Membership | A record that grants a person access to one company under its authorization policy. |
| Company session | A record of signed-in access to one company. It identifies the local company user. |
| Magic link | A link sent to a mailbox so its recipient can confirm control of that mailbox. |

## Owner decisions

### Sign in and accept membership

- Sign-in methods include username and password, X, Google, Facebook, emailed magic links, and emailed tokens.
- Phone proof remains optional if free delivery proves viable.
- After setup, a person joins the main AuthApp only by invitation or explicit addition.
- A tenant administrator can invite a Member. The TenantOwner can invite a Member or an Admin. Email is the default invitation method.
- The recipient proves control of the invited mailbox before choosing a sign-in provider.
- The recipient can use Google with an address different from the invitation address.
- The mailbox proof establishes eligibility for the invitation.
- The invitation names the target role. Member is the default target role.
- The recipient accepts the invitation and completes the chosen sign-in method. These steps activate an account with the invited role in the inviting tenant.
- For username and password, the recipient sets a password. The preferred social path uses an OpenID Connect account.
- A person with a main account needs explicit access to link to a company account. Company-only membership is also possible.
- When a person selects an authorized company, the platform issues a separate company session for the linked local account.
- A suspended tenant denies all tenant app access. The suspension keeps membership records and role assignments.

### Preserve sign-in identity

- Preserve a plus-addressed email alias as a separate user. Use email sign-in for that alias.
- A Google subject maps to one existing local user per company. That link remains stable when the provider changes its email address.
- Matching email addresses do not automatically link accounts. A signed-in person proves an existing method again before adding another method.
- Recovery stays outside the current scope. The discussion covered recovery codes and excluded an administrator override.
- The owner has not decided whether recovery revokes earlier sessions.

```mermaid
sequenceDiagram
    participant Admin as Admin or TenantOwner
    participant App as Company sign-in
    participant Member as Recipient
    Admin->>App: Invite a person with a target role
    Member->>App: Prove control of the invited mailbox
    Member->>App: Choose and prove a sign-in method
    App->>App: Record company membership with the invited role
    App-->>Member: Issue company session
```

The diagram shows how mailbox proof and the chosen sign-in method serve different steps of invitation acceptance.

## Repository observations

- The optional broker supports an upstream authorization redirect and callback. It verifies the sign-in response, reads the upstream profile, and completes local login. The tests exercise simulated Google, GitHub, Facebook, and Twitter providers. [Broker](../../../backends/foundation_auth/src/server/handlers/core.rs#L2082) · [Provider tests](../../../backends/foundation_auth/tests/integration/social_upstream/mod.rs#L1084)
- The broker currently looks for an account by verified email or inserts a local user. A separate provisioning service can store a link between provider subject and local user. The broker does not call that service. [Broker provisioning](../../../backends/foundation_auth/src/server/handlers/core.rs#L2469) · [Provisioning service](../../../backends/foundation_auth/src/server/services/provisioning_service.rs#L157)
- Local registration creates a password account with an unverified email address. The reset request issues a response code without delivery or storage. The finish handler does not verify the code or update the password. These routes give no evidence of sign-in by mailbox proof. [Registration](../../../backends/foundation_auth/src/server/handlers/core.rs#L1260) · [Password reset](../../../backends/foundation_auth/src/server/handlers/core.rs#L1349)
- Provider administration functions exist as callable helpers. The issuer does not mount them as routes. Their tests call the helpers directly. [Administration helpers](../../../backends/foundation_auth/src/server/handlers/provider_admin.rs#L130) · [Helper tests](../../../backends/foundation_auth/tests/integration/provider_admin/mod.rs#L36)
