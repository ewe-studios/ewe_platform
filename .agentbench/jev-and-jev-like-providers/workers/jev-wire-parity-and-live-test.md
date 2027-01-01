# jev-wire-parity-and-live-test

Worktree: .worktrees/jev-and-jev-like-providers

Workbench: jev-and-jev-like-providers
Story: 01-jev-decision-provider

## Assignment

Fix all upstream TypeSafe SDK v0.7.6 wire discrepancies across foundation_ai decision providers, add #[cfg(feature = external-service-tests)] #[ignore] TYPESAFE_API_TOKEN live tests, and run them live against api.typesafe.ai.

## 1 · completed

Applied all TypeSafe SDK v0.7.6 wire-parity fixes and passed live TypeSafe SystemOne API tests.

Evidence: 56 offline tests passed, 2 live api.typesafe.ai tests passed (jev-1.14.0 text + 320x320 PNG image), fmt/clippy/testing-mock/scenario-parity all exit 0.
