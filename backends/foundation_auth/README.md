# foundation_auth — Authentication and Multi-Tenant Identity Provider

`foundation_auth` provides authentication, authorization, and OpenID Connect (`OIDC`) Identity Provider (`IdP`) routing. It also provides passkeys, multi-factor authentication (`MFA`), and multi-tenant policy enforcement for native Rust servers and WebAssembly (`Wasm`) Workers.

## Documentation

- Read the [Production Guide](./docs/production-guide.md) for deployment, authentication flows, security controls, and multi-tenancy operations.
- Read [00-overview.md](./docs/00-overview.md) for crate module overview.
- Read [01-auth-flow.md](./docs/01-auth-flow.md) for core token and session diagrams.

## Companion crates

- [foundation_secrets](../foundation_secrets/README.md) and its [Production Guide](../foundation_secrets/docs/production-guide.md) manage encrypted vault secrets, runtime Service Bindings, and key rotation.
- [foundation_email](../foundation_email/README.md) delivers transactional magic links, email one-time passwords (`OTP`), password resets, ownership proofs, and tenant invitations.

## Reference applications

- [cf-multitenant-auth-app](./examples/cf-multitenant-auth-app/src/lib.rs): Cloudflare Worker running `IdpHandlerCore` on D1 with passkeys, Time-Based One-Time Password (`TOTP`), passwordless email, ownership setup, and Cedar tenant policies.
- [cf-login-app](./examples/cf-login-app/src/lib.rs): Cloudflare Worker demonstrating bidirectional passkey-first and password-first sign-in.
