# deploy-cf-login-app

Worktree: .worktrees/foundation_auth

Workbench: foundation_auth

## Assignment

Deploy cf-login-app to Cloudflare Workers and verify live HTTPS endpoints

## 1 · completed

Deployed cf-login-app with pure-Rust WebAuthn passkeys to https://cf-login-app.trinoxf.workers.dev (version e7793b7e-2166-4ba1-82a2-85801240429b).

Evidence: GET /register 200 (Register with Passkey), GET /login 200 (Sign in with Passkey), GET /api/passkeys 401.
