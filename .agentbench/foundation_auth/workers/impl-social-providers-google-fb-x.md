# impl-social-providers-google-fb-x

Worktree: .worktrees/foundation_auth

Workbench: foundation_auth

## Assignment

Implement and test Google, Facebook, and X OAuth/OIDC adapters, replace NoopIdentityProvider in multitenancy.rs, add conditional social UI buttons matching auth-split-reference, and add automated mock OAuth/OIDC tests

## 1 · completed

Implemented Google, Facebook, and X OAuth 2.0/OIDC adapters, replaced NoopIdentityProvider with UpstreamIdentityProvider, added conditional social UI buttons, and fixed live magic-link GET 404 bug (#3086).

Evidence: social_providers_e2e 6/6, multitenancy_specs 63/63, social_upstream 16/16, cf-multitenant-auth-app 14/14+7/7 Miniflare, clippy+wasm32 exit 0
