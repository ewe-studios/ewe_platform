# OpenID Connect for company application sign-in

OpenID Connect lets an application verify the account that signs in.
The service supplies a signed identity statement for a local company account.
The application checks the statement before it starts its own session.
An external sign-in provider supplies proof to the service.

## Related scenarios

The [company access story](../../02-company-access/STORY.md) describes how a member first joins a company.
The scenarios below check the application’s sign-in result.

| Rule | Scenarios |
| --- | --- |
| [Sign in to a company application](../features/00-application-sign-in.feature) | Return to an existing account, continue after sign-in expires, or remain signed out when identity checks fail. |
| [Keep my company account separate](../features/01-company-account-boundaries.feature) | Request access to another company or use an unlinked method with a matching email address. |

## Glossary

| Term | Meaning |
| --- | --- |
| OpenID Connect (OIDC) | A standard that lets an application verify who signed in. |
| Issuer | The service that confirms a person’s identity and issues a signed statement to an application. Ewe serves this role. |
| Relying party | The application that checks the issuer’s statement before it signs the person in. |
| Identity token (ID token) | The signed statement that names the issuer, the user, and the intended application. |
| Subject | The stable account identifier that the issuer gives the application. |
| Authorization code | A short-lived value that the application exchanges once for tokens. |
| Proof Key for Code Exchange (PKCE) | A mechanism that binds a code to a secret generated for one sign-in attempt. |
| Nonce | A value the application can send to associate an identity token with its original request. |
| JavaScript Object Notation (JSON) Web Key (JWK) | A standard representation of a cryptographic key. Ewe publishes public keys so applications can verify signatures. |

## The launch journey

```mermaid
sequenceDiagram
    actor Alex
    participant App as Company application
    participant Ewe as Ewe issuer
    Alex->>App: Request access to Acme
    App->>Ewe: Request sign-in for this application
    Ewe->>Alex: Establish identity when needed
    Alex->>Ewe: Complete company sign-in
    Ewe-->>App: Return the authorization code through the browser
    App->>Ewe: Exchange the code with proof
    Ewe-->>App: Return signed identity information
    App->>App: Verify the identity and start the application session
```

The diagram shows the exchange between a company member, the application, and the issuer.

The application trusts Ewe to identify Alex. Ewe can use a linked external provider to establish that identity.
The two exchanges each have their own application registration and request data.

## What the system must support

| Stage | Expected behavior for this launch |
| --- | --- |
| Discover the issuer | The application starts with its trusted issuer address. It loads the issuer’s metadata and checks that the issuer matches exactly. The metadata identifies the authorization endpoint, token endpoint, public keys, and supported signing algorithms. [Discovery requirements](https://openid.net/specs/openid-connect-discovery-1_0.html#ProviderMetadata) |
| Start sign-in | The registered application requests the authorization code flow with the `openid` scope. Ewe checks the registered return address before it sends the browser there. An invalid address must never receive a response containing a code. [Authentication request](https://openid.net/specs/openid-connect-core-1_0.html#AuthRequest) |
| Establish identity | For interactive sign-in, Ewe can ask Alex to authenticate and then resume the original request. Ewe establishes authorization to share the requested information. A request with `prompt=none` forbids interaction. If authentication is necessary, Ewe can return `login_required`. [User authentication](https://openid.net/specs/openid-connect-core-1_0.html#Authenticates) · [Error responses](https://openid.net/specs/openid-connect-core-1_0.html#AuthError) |
| Return to the application | Ewe returns a short-lived code to the registered address. When the application supplies `state`, Ewe returns that value and the application checks it. Ewe keeps the application’s request data separate from any external provider’s request. [Successful response](https://openid.net/specs/openid-connect-core-1_0.html#AuthResponse) |
| Exchange the code | Ewe checks the client, return address, code lifetime, and required PKCE proof. A public client cannot keep a shared secret. Current security guidance requires public clients to use PKCE and recommends it for confidential clients. Only one exchange can succeed, including concurrent exchanges. [Code exchange](https://www.rfc-editor.org/rfc/rfc6749.html#section-4.1) · [Proof verification](https://www.rfc-editor.org/rfc/rfc7636.html#section-4.6) · [Security guidance](https://www.rfc-editor.org/rfc/rfc9700.html#section-2.1.1) |
| Verify the result | For this launch, the application checks the signature with the published key. It checks the issuer, intended audience, expiry, and the nonce when it supplied one. It identifies the account by issuer and subject. If verification fails, the application refuses sign-in. [Token validation](https://openid.net/specs/openid-connect-core-1_0.html#IDTokenValidation) · [Stable identifiers](https://openid.net/specs/openid-connect-core-1_0.html#ClaimStability) |

**Company boundary.** Ewe must identify the same linked Acme account on a later sign-in, even if its email changes.
An Acme identity alone grants no membership in another company. Cedar checks permissions for the local company account.
The precise issuer address and subject mapping for each company remain a design detail. [Company boundaries](../../../discovery/02-ownership-and-tenancy.md)

## Current evidence and gaps

| Observation in the issuer | Evidence needed |
| --- | --- |
| The ordinary authorization handler returns a successful transport response containing `login_required` after request validation. | An interactive request reaches the application after sign-in. A silent request returns the appropriate protocol result without interaction. [Authorization handler](../../../../../backends/foundation_auth/src/server/handlers/core.rs#L426) |
| The key handler puts formatted public key text in the Ed25519 key’s `x` field. | An independent client decodes the raw public key bytes from the base64url text in `x` and verifies a real signature. [Key handler](../../../../../backends/foundation_auth/src/server/handlers/core.rs#L406) · [Ed25519 key representation](https://www.rfc-editor.org/rfc/rfc8037.html#section-2) |
| Discovery uses a fixed path prefix and advertises only `EdDSA`. | Published endpoints must match the deployed issuer. The Discovery standard requires support for the identity-token signing algorithm identified by `RS256`. Verify each advertised algorithm. [Discovery handler](../../../../../backends/foundation_auth/src/server/handlers/core.rs#L391) · [Provider metadata](https://openid.net/specs/openid-connect-discovery-1_0.html#ProviderMetadata) |
| Code exchange requires a client secret and checks the verifier only when it receives one. Code lookup and deletion use separate calls. | A registered public client can complete its exchange with PKCE. Missing or incorrect proof fails for a bound code. Repeated or concurrent exchanges yield at most one success. [Exchange handler](../../../../../backends/foundation_auth/src/server/handlers/core.rs#L497) |
| The social callback passes its provider nonce into the application login result. The social code creation path omits the application’s proof challenge. | An independent application verifies its original nonce. Its own verifier is required at exchange after a social sign-in. [Social callback](../../../../../backends/foundation_auth/src/server/handlers/core.rs#L2267) · [Code creation](../../../../../backends/foundation_auth/src/server/handlers/core.rs#L1038) |

## What counts as proof

Use a separately configured relying application and its own client library.
Start with discovery and finish with a verified company identity and an application session.
Check the published keys, the original application proofs, code reuse, and rejection of another company’s identity.
Run the journey through the deployed interfaces. The existing company session checks cover a different part of this journey.
This review provides source evidence. The complete application journey still needs a passing result. [Runtime acceptance](../../../discovery/05-runtime-acceptance.md)
