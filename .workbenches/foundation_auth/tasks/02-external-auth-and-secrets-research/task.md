---
id: task-02
status: in_progress
depends-on: []
blocks: [story-00, story-02, story-03]
checks: [research-approval]
---

# External authentication and secrets research

## Outcome

Approved research notes record findings across Pi, Roam, `remy-id`, `remy-secrets`, and upstream Sigillo.
The findings guide `foundation_auth` and a future `foundation_secrets` crate for Cloudflare, baremetal, and WebAssembly (Wasm).

## Why this is not a story

The team must settle technical boundaries before writing new authentication or secrets stories.
This research evaluates existing libraries and architectural differences without changing user-facing behaviour.

## Dependencies

- None.
- Blocks `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.

## Steps

1. Inspect Pi, Roam, `remy-id`, `remy-secrets`, and upstream Sigillo sources and design boundaries.
2. Compare `remy-secrets` with upstream Sigillo and document every architectural and behavioural difference.
3. Evaluate how each project informs `foundation_auth` and a future `foundation_secrets` crate across Cloudflare, baremetal, and Wasm.
4. Present findings to the owner and resolve all open questions one at a time.
5. Record approved research notes only after the owner confirms each decision and approves the text.

## Checks

| Check | Command | Expected |
| --- | --- | --- |
| research-approval | `find .workbenches/foundation_auth/stories -path '*/research/*.md' -print0 \| xargs -0 -n1 python3 .workbenches/foundation_auth/tools/checks/research-approval/check.py` | Exit 0; every recorded research note carries valid owner approval metadata. |

## Done when

- Findings cover Pi, Roam, `remy-id`, `remy-secrets`, and upstream Sigillo, including `remy-secrets` versus Sigillo differences.
- The owner confirms the design implications for `foundation_auth` and `foundation_secrets` on Cloudflare, baremetal, and Wasm.
- Recorded research notes pass `research-approval` in a fresh agent.
- `progress.md` and `learnings.md` are current.

## Risks and rollback

- Risk: agents record unconfirmed assumptions as settled design decisions. Mitigation: discuss findings with the owner before writing approved notes.
- Rollback: revert unapproved research drafts and reopen discussion with the owner.
