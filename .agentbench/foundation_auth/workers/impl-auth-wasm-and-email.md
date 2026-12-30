# impl-auth-wasm-and-email

Worktree: .worktrees/foundation_auth

Workbench: foundation_auth

## Assignment

Unblock foundation_auth server core on Wasm, replace webauthn-rs with shared::webauthn, fix ProviderCrypto/ProvisioningService, mount provider_admin, persist allowed_audiences, and wire foundation_email for magic link, email OTP, and password reset

## 1 · completed

Completed Wave 2 Step 2 in foundation_auth.

Evidence: Unblocked foundation_auth server core on wasm32 (0 warnings), replaced webauthn-rs with shared::webauthn, fixed ProviderCrypto/ProvisioningService, mounted 6 provider_admin routes, persisted allowed_audiences, wired foundation_email for magic link/email OTP/password reset; all targeted tests (58/58), clippy --no-deps, and wasm32 checks exited 0
