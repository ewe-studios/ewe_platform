# Verify two personal agent Workers

This check uses the same agent name in two disposable Cloudflare Workers.
Each owner uses their own sign-in and talks to their own model service.
The agent client uses generated remote procedure call (RPC) requests.

## Run the local check

On the Mac, use Node.js, Wrangler 4.170.0, and the project Rust tools.
Set `EWE_WRANGLER_BIN` to the Wrangler executable. Set `EWE_WORKER_MODULE_DIR` to the built Worker module directory.
From the repository root, build and test the agent-enabled Worker:

```sh
worker-build --release --no-opt --out-dir "$EWE_WORKER_MODULE_DIR" infrastructure/sandbox_worker -- --locked
node backends/foundation_ai_agentrpc/tests/cloudflare/personal_agent_pair.mjs
```

The check starts two local Workers with separate synthetic Access applications and model routes.
Each client receives its expected text and one completion event.
The first owner's second call contains the first call's history. The second owner's model receives only its own prompt.
The check removes both agents, checks both lists, and closes both Workers.
The check passes on Apple M5 with macOS 27.2.1, Node.js 26.13.1, and Wrangler 4.170.0.

## Run the positive check for approved hosted Workers

On the operator machine, use two dedicated agent-enabled projects in the approved account.
Use separate Worker storage, Access applications, exact-email policies, and model routes.
Each model route must serve the `pair-fixture` model and return its own deterministic reply.
Use the [personal provisioning guide](how-to-provision-a-personal-cloudflare-worker.md) to create the disposable resources.
Use the [deterministic model fixture](../../../../../infrastructure/sandbox_worker/test/fixtures/paired-agent-model/README.md) for each model route.
Keep the provider's management credential on the operator machine.

On the verification machine, register each verified Worker in a separate native client registry directory.
Sign in as the corresponding owner in a separate browser profile. The client saves each session in its own registry.
Set these environment variables before you run the check:

| Variables | Values |
| --- | --- |
| `CF_PAIRED_AGENT_A_REGISTRY_DIR` and `CF_PAIRED_AGENT_B_REGISTRY_DIR` | Absolute paths to the two configured registry directories. |
| `CF_PAIRED_AGENT_A_ALIAS` and `CF_PAIRED_AGENT_B_ALIAS` | The saved aliases of the two disposable Worker registrations. |
| `CF_PAIRED_AGENT_A_EXPECTED_TEXT` and `CF_PAIRED_AGENT_B_EXPECTED_TEXT` | The distinct exact replies configured for the model fixtures. |

Run the positive check from the repository root on the verification machine:

```sh
cargo test --locked --profile uat -p foundation_ai_agentrpc --no-default-features \
  --features testing --test mod cloudflare::personal_agent_pair::paired_personal_agent_owners_complete_turns \
  -- --ignored --exact
```

The check verifies each saved owner identity and confirms the fixture model before creating an agent.
It reads the full turn stream and confirms each owner list is empty after teardown.
Check the two model histories. The first model must see only the first owner's two turns.
The second model must see only the second owner's turn.

Use the operator machine to remove the disposable Workers, their Access applications, and their model resources.
Confirm those resources are absent in the provider inventory. Clear the disposable client sessions.

The hosted positive check passes on Apple Silicon macOS on 20 December 2026.
Each owner receives the exact fixture reply and one completion per turn. Both agent lists are empty after removal.
A request without credentials to each public origin returns status 401 and its Access challenge.
Provider inventory confirms removal of the four disposable Workers, both Access applications, both container applications, six namespaces, and both image tags.
The operator removes both temporary registries and both model secret files.
The owner excludes cross-owner sign-ins from the hosted check.
The [local synthetic authorization test](../../../../../infrastructure/sandbox_worker/test/personal-agent-owner.mjs) checks caller rejection before agent dispatch.
[Hosted proof](../../../../../specifications/completed/83-agent-rpc-serving-system/progress.md#hosted-positive-agent-check-on-20-december-2026)
