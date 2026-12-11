---
feature: "Cloudflare demo: sandbox and agent RPC in one application"
status: "original scope complete and container model extension verified"
priority: "high"
model: "sonnet"
phase: "3"
depends_on: ["00-live-proof"]
crates: ["foundation_sandbox", "foundation_ai_agentrpc", "foundation_http"]
---

# Feature 06: Cloudflare demo — sandbox and agent RPC in one application

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Durable Object (DO); Worker (a Cloudflare program); command-line
interface (CLI); end-to-end (e2e).

## 1. Goal

One example under `examples/` shows the system in real life on Cloudflare: a web page
creates a sandbox, runs a command in it, reads a file, and holds one agent turn. The
example deploys with `wrangler`, so the same application is also the live end-to-end
(e2e) test (#1221).

## 2. Why a demo and not a test Worker

`wrangler dev --local` gives a working container TCP port to one container per Worker
process (#1221). Two sandboxes cannot run locally. The real runtime has no such limit.
A deployed demo proves the production path, and a user can open it.

`wrangler` stays the deployment tool: `wrangler dev` for the parts that work locally,
`wrangler deploy` for the live run.

## 3. The application

| Part | What it does |
|---|---|
| Web page | Shows how many sandboxes run. A button asks the system to create two more, each its own Durable Object. One tab per sandbox holds a command console and one agent turn, so a user talks to each sandbox on its own |
| Sandbox service | The existing `SandboxDo`, `SandboxIndexDo` and container binding from `infrastructure/sandbox_worker`; `List` gives the count and the tabs |
| Agent service | The existing worker host of `foundation_ai_agentrpc` with one model per sandbox, one conversation per sandbox |
| Config | `wrangler.toml` with the container image, the three DO bindings, one route, and a preview name for CI |

The page is static HTML and WebAssembly (wasm) from `foundation_http::wasm`; no framework.

**The count** comes from the sandbox index through `List`. It updates after each create and destroy. Two sandboxes are the case the local runtime cannot run (#1221), so the deployed demo proves it.

**Remote model paths** use the provider settings in the table.

| Tab | Model path | Configuration |
|---|---|---|
| 1, 3 | Cloudflare Workers AI | The `AI` binding of the Worker; no network key in the page |
| 2 | OpenRouter | The OpenAI-compatible provider with base URL `https://openrouter.ai/api/v1` and `OPENROUTER_API_KEY` as a Worker secret |

Each tab names its model path. A path whose secret or binding is absent shows that plainly, and the live test names it instead of failing silently.

The demo had a third path: a deterministic echo server in the sandbox container. The owner removed it on 2026-11-28. The slave must not have a model mode. Issue #1276 tracks the approved third path. See the container model extension below.

**Files of the example:**

| File | Content |
|---|---|
| `wrangler.toml` | Container image, the three DO bindings, the AI binding, the route and a preview name suffix |
| `mise.toml` | `deploy` (build and deploy the persistent `ewe-sandbox-demo`, print the URL), `test` (preview run with teardown), `destroy` (remove the Worker and its container) |
| `test/live.sh` | The four steps, two more sandboxes, one turn per model path, then teardown |
| `README.md` | What it shows, the model paths, prerequisites and the secrets, the `mise run` commands, the URL, how to use each tab, the cost of one run, and the `wrangler dev` limit (#1221) |

`cd examples/cf-sandbox-demo && mise run deploy` is the whole redeploy. The README must let a reader who does not know the repository deploy and use the demo from that file alone.

## 4. Tests

| Test | Oracle |
|---|---|
| `test/live.sh` against a deployed preview name | create, exec, file write/read, one turn, destroy, then a delete of the Worker and its container |
| `test/live.sh` creates two more sandboxes | the count rises by two, each tab's command returns its own output, one agent turn in each tab, then destroy all and the count returns to zero |
| `test/live.sh` one turn per model path | Workers AI and OpenRouter each produce a non-empty answer, and the result names the provider used |
| the local part that `wrangler dev` supports | the page loads and the control probe answers |
| teardown runs on every path | conservation: no Worker and no container remain |

## 5. CI

The continuous integration (CI) run does not deploy this example. CI keeps the
`wrangler dev` job, which runs the 13 tests local mode can run, and it does not need a
Cloudflare credential. A deploy is an engineer's action: `mise run deploy` on any machine
where the Cloudflare environment is present. The owner decided this on 2026-11-28: CI
focuses on `wrangler`; the examples show a real deploy of the agent RPC and the sandbox.

`test/live.sh` is the live test an engineer runs after a deploy, and the same script is the
record of the proof.

## 6. Done when

- `cd examples/cf-sandbox-demo && mise run deploy` deploys the demo and prints its URL.
- The README lets a reader deploy and use the demo from that file alone.
- `test/live.sh` passes against the deployed preview and leaves nothing behind.
- The page shows the count, the two new sandboxes and one tab per sandbox.
- Each tab answers through its model path.
- The CI job is green, or says plainly why it did not run.
- The persistent demo URL is in `progress.md` and in the report to the owner.

## 7. The deployment matrix

The page offers one create action for each row. The count maximum is six. The
agent runtime is the same on three hosts: a container process, a Durable Object
(DO) in process, and a Worker in process. The demo selects a deployment option
and a model path, then calls `foundation_sandbox` and `foundation_ai`.

| Row | Deployment option | Model path | What it proves |
|---|---|---|---|
| 1 | DO only | Workers AI | The agent service runs in the sandbox DO. `foundation_sandbox` gives the record. There is no container and no operating-system isolation. |
| 2 | DO only | OpenRouter | The same DO agent runner with the OpenRouter catalog. |
| 3 | Container | Workers AI | The container runs `agent-slave` for `exec` and files. The model turn uses the catalog. |
| 4 | Container | OpenRouter | The same container with the OpenRouter catalog. |
| 5 | Worker only | Workers AI | The negative control: the agent runner lives in the Worker isolate with no durable state. It shows what breaks: loss on an isolate restart or a deploy, no per-sandbox serialization, no idle stop and count drift. |
| 6 | Container | Local model | The native agent streams a turn from the pinned model through the selected container. |

The Worker-only row exists to show the cost of no DO. It does not have a
durable record, an idle alarm or a serialized per-sandbox history. The proof
must name every limit that it exposes.

### The text shape of one row

An HTTP model provider streams snapshots: each chunk re-sends the assistant
text so far. The client chooses one of three shapes:

| Shape | Each event | Page behavior |
|---|---|---|
| Delta | New text | Appends the text. |
| Complete | The whole text so far | Replaces its text. |
| Final | The whole message, once | Shows the message once. |

The OpenRouter + DO row asks for Complete and the page replaces. Every other
row asks for Delta and the page appends. The shape travels on
`CreateInstanceRequest.text_delivery`, is stored with the instance, and reaches
the page in the `x-ewe-text-delivery` header. A Complete row sends one JSON
line per turn event, so the page sees each event boundary. The page reads the
shape from the row; it does not hard-code one behavior.

The live proof on 2026-11-29 read the OpenRouter + DO row with Complete: four
events, and the answer `one two three four five` read once. The Workers AI + DO
row read with Delta and appended to `One two three four five`. The row chat
sent `x-ewe-text-delivery` and `x-ewe-text-framing`; the bounded tail held no
`exceededCpu`.

### Status (2026-11-29)

The `foundation_sandbox` no-substrate deployment option is in. `SubstrateKind`
`None` creates a ready record with no driver, no slave and no container; `exec`
and files answer `SandboxError::NoContainer`.

Issues #1367, #1368 and #1370 are fixed on `fix/agent-host-dispatch`:

- #1367: `WorkerHost::dispatch_local(request, Principal)` and
  `Orchestrator::dispatch_local` serve a caller in the same isolate. The caller
  builds the principal; the external auth providers stay strict.
- #1368: the sandbox Durable Object (DO) owns an `AgentInstanceObject` and
  routes every agent service path to it. The instance history is in the DO SQL
  storage. The proof Worker had no container binding, and no container started.
- #1370: `WorkerLocalDriver` and `SandboxManager::worker_local` give the
  Worker-local deployment option. The records live in the isolate, and a
  restart loses them.

The live proof deployed a preview Worker, created and read back a Worker-local
sandbox, and answered `GetCapabilities`, `CreateInstance` and `ChatStream` from
the sandbox DO. The answer was `Hello! 👋`, and the bounded log tail held no
`exceededCpu`. The preview Worker is deleted. The result is in `progress.md`.

The `foundation_ai` `AI`-binding provider is on this branch: `BindingAiProvider`
over the `AiBinding` adapter. The host catalog gains the binding model at
`workers-ai-binding` (`AGENT_RPC_BINDING_MODEL`), and the DO host and the Worker
host share `build_catalog`, so both hosts reach it. This closes #1369.

The remote-provider rows run on the persistent demo
`https://ewe-sandbox-demo.trinoxf.workers.dev`. The page offers one create button
for each row. The proof in `progress.md` holds five chats (two DO, two container
and one Worker), the evidence on both container rows, the typed
`this sandbox has no container` answer on the DO and Worker-only rows, and a
bounded log tail with no `exceededCpu`.

## Approved container model extension

The owner pre-approves the persistent container model path in issue 1276.
The deployed page creates an instance through its Durable Object.
The container starts the sandbox slave and the manifest-defined native agent service.
The agent service loads the pinned small instruction model with llama.cpp.
Restrict Worker calls to the selected sandbox and its declared agent service.
Use the existing authenticated route and keep model credentials off the page.
The example uses one shared workspace. Each visitor sees the shared sandbox list.
The tabs, model choices, and stop-all action belong to that example.
A service credential permits only a request to the selected sandbox and its declared service.
The Durable Object and the slave keep that credential private.

Keep the native model listener on loopback. Verify the fixed service route in a deployed container.

```gherkin
Scenario: Run a local model in the selected sandbox
  Given the persistent demo can create two independent container instances
  When the user sends a prompt to the first instance
  Then its native model streams a reply through the Worker
  And an unauthorized call fails
  When the first instance stops
  Then the second instance still serves a turn
  And the control plane remains available
```

## Container model verification

The selected container streamed eight events from llama.cpp. The second container served another turn after the first stopped.
The shared deployment passed a separate check. See the [deployment record](https://github.com/ewe-studios/ewe_platform/commit/23875e9bf).
