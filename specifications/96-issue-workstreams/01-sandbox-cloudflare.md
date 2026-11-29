# Set 1: Sandbox and Cloudflare

Owner branch: `fix/ws-sandbox`. Related specs: 77, 92.

| Issue | Severity | Problem | State |
|---|---|---|---|
| #1221 | high | `wrangler dev` local container runtime rejects the port of every container after the first | open |
| #1281 | high | The nested stop test hangs about 10% of runs on a lost wake | open |
| #1369 | high | The demo Workers AI path calls the `AI` binding instead of `foundation_ai` | open |

## #1221: the second container port is rejected

A local Worker that starts two containers cannot open a port on the second one. The failure
comes from the local container runtime in `wrangler dev`, not from the control plane.

Steps:
1. Reproduce with two containers in one Worker under `wrangler dev --local`, using the
   `sandbox-cloudflare` test harness.
2. Name the exact rule the runtime applies: the port owner, the instance name, or the socket
   path.
3. Fix the control plane if it asks for the port twice, or record the runtime limit and file an
   upstream issue with the reproduction.
4. Prove: a test with two containers passes, or a clear typed error names the limit.

## #1281: the nested stop test hangs on a lost wake

The test `e2e_nested_stop_parent` hangs in about one run in ten. The cause is a lost wake on the
stop path.

Steps:
1. Reproduce with the saved hammer loop: 300 runs of the single test binary on Linux.
2. Trace the wake chain from the parent stop to the child task. Find where a wake fires before
   the consumer registers, or not at all.
3. Fix the wake, not the test. Keep the test unignored.
4. Prove: 300 of 300 runs pass, and the whole suite passes.

## #1369: the demo calls the binding directly

The OpenRouter path uses the catalog. The Workers AI path calls `env.ai()`.

Steps:
1. Check the matrix code from PR #1382: every row must reach the model through
   `foundation_ai` (`BindingAiProvider` for the binding).
2. If the demo still calls `env.ai()`, remove it; the small `AiBinding` adapter is the only
   binding code.
3. Prove: `grep` finds no `env.ai(` or `worker::Ai` outside the adapter, and a live chat on a
   Workers AI row works. Close the issue with that evidence.

## Finish

Commit and push each fix. Update the table with the commit and the evidence. Merge the branch
through its own pull request.
