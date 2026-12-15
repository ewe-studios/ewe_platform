# release_acceptance

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Implement missing automated release acceptance for issue 2076 under approved task 06. Prove rejection of incomplete release inputs.

## 1 · active

The release index now rejects a different image digest for either architecture. The focused test failed before the check and passes after it. All 13 focused Python tests pass on Apple Silicon with macOS 27.2.1. Next, inspect the hosted agent request and owner publication gates.

Evidence: PYTHONDONTWRITEBYTECODE=1 python3 -m unittest ci.test_sandbox_preset_handoff ci.test_sandbox_preset_native_manifest ci.test_sandbox_cloudflare_push_workflow

## 2 · completed

The digest fix is on the integration branch at a66038d4b and tracked by issue 2500. The release job now checks the installed Firecracker agent with a loopback capabilities request. The same probe checks both producer containers before disk export. Apple Silicon passes 15 Python tests, workflow and shell syntax, and the request to the existing native Agent RPC executable. The exact Linux release artifacts are absent locally, so the hosted release proof remains pending.

Evidence: Ran python3 -m unittest ci.test_sandbox_preset_handoff ci.test_sandbox_preset_native_manifest ci.test_sandbox_cloudflare_push_workflow, actionlint, bash -n, git diff --check, and ci/check_sandbox_preset_agent.sh with target/uat/ai_agentrpc.
