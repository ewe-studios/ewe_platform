# cf-sandbox-demo

See the [operator how-to](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md) for direct commands and expected results.

The Cloudflare demo of spec 92 feature 06 is a persistent interactive control plane.
An operator can use the page to create another sandbox instance.
Each container-backed sandbox has its own selected Durable Object and container.
Keep the persistent Worker and its application available across operator sessions.

## Primary local model path

```mermaid
flowchart LR
    Worker --> Object[Selected Durable Object]
    Object --> Container
    Container --> Slave[Sandbox slave]
    Slave --> Agent[Agent RPC service]
    Agent --> Llama[llama.cpp]
    Llama --> Model[Small GGUF model]
```

The selected Object forwards the sandbox session into its container.
The slave runs the agent service there. That service runs inference with `llama.cpp` and a small local GGUF model file.
The GGUF file contains the model weights.
[Issue #1276](https://github.com/ewe-studios/ewe_platform/issues/1276) tracks the local model implementation.
Choose **Local model + container**. Send a prompt in its tab or use its `@sandbox-N` name in central chat.
The sandbox streams a reply from SmolLM2-135M-Instruct on its central processing unit (CPU).
The demo selects tokens deterministically and limits local replies to 64 tokens by default.
The image verifies the model archive bytes during the build and includes the Apache 2.0 license.
The pinned weights are the [Q4_K_M quantization](https://huggingface.co/unsloth/SmolLM2-135M-Instruct-GGUF/tree/9e6855bc4be717fca1ef21360a1db4b29d5c559a) of the [base model](https://huggingface.co/HuggingFaceTB/SmolLM2-135M-Instruct).

The demo is one shared workspace. All tabs show the same list and can stop all sandboxes.
Local model tabs expose chat. The Worker restricts each model call to the selected sandbox and its declared service.

Use the persistent deployment steps below for the interactive page.
Keep that operator endpoint behind your access controls.
The existing browser matrix uses the configured remote model providers.
The preview tests create and remove only their own generated names.

## Check local control replies

Build the release Worker with the pinned Worker build tool.
Use the Miniflare package that ships with the pinned Wrangler installation.

```sh
node tests/control-replies.cjs ./build /path/to/node_modules/miniflare
```

The check uses local Workerd and a fixture Durable Object. It tests a capped error and two successful status responses.
[Sandbox operator guide](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md)

## Choose a separate name for a Wrangler deployment

Set `EWE_DEMO_NAME` when you use `mise run deploy` for a distinct demo.
The name applies to the Worker, container application, and agent public address.
The task removes its temporary configuration after the command exits.
Without `EWE_DEMO_NAME`, the task uses the configured persistent name.

Run `python3 tests/test_deploy_names.py` for a local check with a Wrangler stub.

## Deploy the project with its Rust task

Build the Worker bundle and prepare the container files with `mise run build`.
Stage both artifacts on the machine that runs the deployment task.
For a macOS source build, check that `clang --print-targets` includes `wasm32`.
If the target is missing, install LLVM with `brew install llvm`.
Add `$(brew --prefix llvm)/bin` to the start of `PATH`.
Provide `CLOUDFLARE_ACCOUNT_ID`, `CLOUDFLARE_API_TOKEN`, and `OPENROUTER_API_KEY` in its environment.
The task uploads the model credential as a Worker secret.
Keep the deployment credential on the machine that runs the task.

```bash
mise run build
docker build --platform linux/amd64 --tag ewe-cf-demo:local .
cargo run --locked -- tasks deploy
```

The task reads the project bindings, migrations, and container settings from `wrangler.toml`.
It uses `build/index.js` by default.
Use `--worker-main` for a different bundle path or `--guest-image` for a different local Docker image.
The command prints the persistent Worker address and container image.
Keep the operator address behind your access controls.

Use a separate preview to test the project deployment and its selected container.

```bash
EWE_DEMO_GUEST_IMAGE=ewe-cf-demo:local test/project-deploy.sh
```

The test checks the interactive page and creates, runs a command in, and stops one selected container.
It then removes only the preview and its resources.
The model matrix has its own live test in `test/live.sh`.
The standalone sandbox acceptance test below uses a different plan and a protected sandbox service.

## Run the disposable Rust acceptance test

Build the Worker and guest with the source build below.
Stage the demo image in the Linux AMD64 Docker Engine.
Set the account and token described in the [operator guide](../../../../docs/sandbox.md#deploy-a-cloudflare-control-plane).

```bash
docker build --platform linux/amd64 --tag ewe-cf-demo:local .
EWE_DEMO_OWNER_EMAIL=owner@example.com EWE_DEMO_GUEST_IMAGE=ewe-cf-demo:local test/rust-deploy.sh
```

Replace `owner@example.com` with the email address of the test control plane owner.
The test invokes `ewe_sandbox deploy cloudflare` with this owner and a unique control plane name.
It checks list, token rejection, create, execute, and stop.
It verifies that a repeat creation fails and the first deployment remains available.
It keeps the token in a private temporary file and removes the Worker, application, and registry image.
The test uses the account and registry APIs for cleanup.
The deployed preview uses the protected sandbox service. It needs the Worker secret `SANDBOX_TOKEN`.

The script checks the Rust control plane with the sandbox client.
Use `test/live.sh` for the separate browser and model matrix proof.

### Cloudflare capability diagnostics

Set `EWE_DEMO_PROBE_KVM=1` to record the container's `/dev/kvm` device.
Cloudflare describes the container as running inside its own micro virtual machine. Its sandbox documentation rules out host hardware access.
[Container runtime](https://developers.cloudflare.com/containers/concepts/architecture/#container-runtime) · [Sandbox limits](https://developers.cloudflare.com/sandbox/sdk/concepts/containers/#limitations)

The Cloudflare demo runs the agent and local model in the Durable Object's container.

## What the page shows

- How many sandboxes run. The count comes from the sandbox index.
- A **Refresh** button that reads the index again. The page does not reload.
- Six create buttons, one for each row of the deployment matrix. Each adds one
  sandbox and stores its deployment option and model path as labels of the
  sandbox spec, so a tab keeps both when the list changes. **Local model +
  container** starts a sandbox that serves the pinned model.
- A **sandboxes strip** below the create buttons. One card holds each sandbox.
  Each card has its own message box, so the user writes to that sandbox
  directly. The strip reads the index again after every create and every
  destroy.
- A **central chat** tab. Type `@name message` or `@[name] message`, for
  example `@sandbox-2 hello` or `@[sandbox-2] hello`. The Worker routes the
  turn to the named sandbox. Each answer shows the responder name, for example
  `[sandbox-2]`. An unknown name answers a clear error that lists the names
  that exist. A message without a name is refused.
- One tab per sandbox. A tab holds an evidence panel, a command console, a file
  write and read, and one agent conversation.
- Above each answer, one small line names the model path, its service, its
  address and its protocol. The Worker sends these values as response headers.
  It does not leave the page to guess them.
- Each tab runs the model path that its create button chose, so two tabs stream
  two answers at the same time.

## The deployment matrix

The same agent runtime runs on three hosts: a container process, a Durable
Object (DO) in process and a Worker in process. Every row calls
`foundation_sandbox` for the sandbox record and `foundation_ai` for the turn.

| Create button | Deployment | Model path | What it needs |
|---|---|---|---|
| Workers AI + DO | DO only, no container | Workers AI through the `foundation_ai` binding provider, model `@cf/meta/llama-3.3-70b-instruct-fp8-fast` | Nothing. The `AI` binding is in `wrangler.toml`. |
| OpenRouter + DO | DO only, no container | OpenRouter through the agent catalog, at `https://openrouter.ai/api/v1` | The Worker secret `OPENROUTER_API_KEY`. |
| Workers AI + container | Container | The same Workers AI binding provider | Nothing. |
| OpenRouter + container | Container | The same agent catalog | The Worker secret `OPENROUTER_API_KEY`. |
| Worker only | Worker isolate, no DO, no container | The same Workers AI binding provider | Nothing. The record lives in this isolate and is lost on a restart or a deploy. |
| Local model + container | Container | SmolLM2-135M-Instruct through llama.cpp | The pinned model in the image. |

The tab names its path and its model. A path whose secret or binding is absent
shows the missing value in its tab. The live test prints the same value and
does not fail silently.

## Prerequisites

1. A Cloudflare account with Workers and Containers enabled.
2. Node 22 or newer.
3. The pinned tools of `ci/sandbox.toml`:
   - `wrangler` 4.170.0: `npm install -g wrangler@4.170.0`
   - `worker-build` 0.8.7: `cargo install worker-build --version 0.8.7`
4. A Rust toolchain with the `wasm32-unknown-unknown` and
   `x86_64-unknown-linux-musl` targets. The `mise run build` task adds the
   musl target.
5. Docker. `wrangler` uses it to build and push the container image.
6. [mise](https://mise.jdx.dev/) for the three tasks.
7. Initialize the pinned model engine source with `git submodule update --init --depth 1 tools/llama.cpp` at the repository root.
8. Build the agent host on Ubuntu 24.04 AMD64 with Clang, libclang, CMake, pkg-config, and protoc.
   On another host, set `EWE_DEMO_NATIVE_AGENT` to that build's `ai_agentrpc` binary.
9. Set these values in the shell.

| Name | What it is |
|---|---|
| `CLOUDFLARE_ACCOUNT_ID` | The Cloudflare account identifier. |
| `CLOUDFLARE_API_TOKEN` | An API token with Workers Scripts Edit, Containers Edit and Workers AI Read. |
| `OPENROUTER_API_KEY` | The OpenRouter key. It becomes the Worker secret of the same name. |

`CLOUDFLARE_WORKERS_AI_API_TOKEN` is accepted in place of
`CLOUDFLARE_API_TOKEN` when it holds the same permissions.

## Deploy

```bash
cd backends/foundation_sandbox/examples/cf-sandbox-demo
mise run deploy
```

`mise run deploy` does four steps:

1. Builds static `agent_sandbox` for `linux/amd64`. The container starts it with `slave`.
2. Builds the Worker module with `worker-build --release`.
3. Deploys the Worker, its three Durable Object classes and its container.
4. Sets the `OPENROUTER_API_KEY` secret and prints the URL.

The URL shape is `https://ewe-sandbox-demo.<account-subdomain>.workers.dev`.
Open it in a browser.

`mise run deploy` is the whole redeploy. A later deploy keeps the secrets.

### Run the live proof

```bash
cd backends/foundation_sandbox/examples/cf-sandbox-demo
mise run test
```

`mise run test` deploys a preview name, runs `test/live.sh` against it, and
deletes the preview Worker and its container. The proof does these steps:

1. The probe answers 200.
2. The count starts at 0.
3. It creates one sandbox.
4. Tab 1 runs `uname -a`.
5. Tab 1 writes a file and reads the same bytes.
6. Tab 1 holds one Workers AI turn.
7. It creates two more sandboxes; the count is 3.
8. Tab 2 and tab 3 each run their own command and get their own output.
9. Tab 2 holds one OpenRouter turn and tab 3 holds one Workers AI turn. The
   central chat routes to tab 3.
10. It destroys all sandboxes; the count returns to 0.
11. It deletes the Worker and its container and lists both, to prove that
    nothing remains.

The script exits non-zero when a step fails. A machine without the Cloudflare
values prints which value is missing and returns 0; the live run did not
happen.

### Run the container model proof

```bash
cd backends/foundation_sandbox/examples/cf-sandbox-demo
EWE_DEMO_TEST_MODEL_ONLY=1 mise run test
```

The test deploys a separate preview. It checks two streamed replies, stops one sandbox, and checks another reply from the second.
It checks the selected sandbox identifier, the model metadata, and access restrictions for public maintenance calls.
It removes its preview after the checks. This test needs Cloudflare deployment access.

### Run the agent-host proof

```bash
cd backends/foundation_sandbox/examples/cf-sandbox-demo
mise run agent-proof
```

`mise run agent-proof` deploys the preview Worker of
`wrangler.agent-proof.toml`, runs `test/agent-proof.sh`, and deletes the
preview Worker. That file has one Durable Object class, `SandboxDo`, and no
container binding, so no container starts. The proof does these steps:

1. It creates a Worker-local sandbox, reads it back, and runs one command that
   answers the typed `NoContainer` error. The record lives in the Worker
   isolate; no Durable Object and no container run.
2. `GetCapabilities` on the agent runtime in its own Durable Object
   names the configured OpenRouter model.
3. `CreateInstance` makes one instance in the Durable Object SQL storage.
4. `ChatStream` answers with model text, read one Connect frame at a time.
5. It shows the last 40 lines of a `wrangler tail` run and checks that the log
   holds no `exceededCpu`.
6. It deletes the preview Worker and lists the containers, to prove that
   nothing remains.

It needs `OPENROUTER_API_KEY` and the Cloudflare login (or
`CLOUDFLARE_API_TOKEN`).

### Remove the persistent demo

```bash
cd backends/foundation_sandbox/examples/cf-sandbox-demo
mise run destroy
```

## Use a tab

- **Evidence.** Click **Run evidence**. The tab runs four commands in its own
  sandbox: `hostname`, `uname -a`, the first three lines of
  `/etc/os-release`, and `uptime`. It also shows the sandbox identifier and the
  Durable Object name from the API. Three tabs show three different
  hostnames. The page runs `head -n 3 /etc/os-release`, because no shell runs a
  command line.
- **Command console.** Type a command line and click **Run**. The console shows
  the standard output and the standard error as they arrive. The last line has
  the exit code. No shell runs the line: the page splits it on spaces and sends
  the argument vector. A quoting character is a literal part of an argument.
- **File write and read.** Type a path and the content, then click **Write**.
  Click **Read** to read the same path. The path is relative to `/workspace`.
  The parent directory must exist, so use `hello.txt`, not `notes/hello.txt`.
- **Agent turn.** Type a prompt and click **Send**. The answer streams into the
  box. The tab names the model path. An absent secret shows its name in the
  box.
- **Destroy this sandbox.** The container and the Durable Object stop, the
  count falls by one, and the other tabs stay.

## Write to a sandbox

- **From a card.** Type the message in the card of the sandbox and click
  **Send**. The turn runs in that sandbox only.
- **From the central chat.** Type `@name message` or `@[name] message`. The
  names are `sandbox-1`, `sandbox-2`, and so on, in creation order. The sandbox
  identifier is also accepted. Each answer shows the responder name and its
  metadata line.

## The metadata line

Each answer has one line with four values from the Worker. The stored path of
the sandbox gives the values:

| Model path | Service | Address | Protocol |
|---|---|---|---|
| `workers-ai` | Workers AI | `binding AI` | `HTTPS` |
| `openrouter` | OpenRouter | `https://openrouter.ai/api/v1` | `HTTPS` |
| `local-gguf` | llama.cpp | Selected sandbox | Connect RPC |

The Worker sets these response headers: `x-ewe-model-path`, `x-ewe-model`,
`x-ewe-model-service`, `x-ewe-model-address`, `x-ewe-model-protocol`,
`x-ewe-sandbox-id` and `x-ewe-sandbox-name`. `GET /api/sandboxes` sends the same
values as JSON fields, with the name and the Durable Object name.

## Cost of one run

- The Workers AI path uses the free daily Workers AI allocation. One short turn
  uses a small part of it.
- The OpenRouter path uses the paid model in `OPENROUTER_MODEL` (default
  `google/gemma-3-27b-it`). It costs 0.08 USD per million input tokens and
  0.16 USD per million output tokens. The earlier free model is rate-limited
  upstream with HTTP 429.
- Cloudflare bills the containers by the time that they run. The live proof
  keeps three `lite` containers for a few minutes. One full proof costs cents
  or less.

Change a model in `wrangler.toml` (`WORKERS_AI_MODEL`, `OPENROUTER_MODEL`) and
deploy again to use another model.

## Limits

An idle sandbox stops after `SANDBOX_IDLE_TIMEOUT_SECONDS`, which is 480
seconds in this demo. The value stays below the container sleep of about 600
seconds, so the clean stop removes the record and the index entry before the
container sleeps. A tab chat touches the sandbox Durable Object, so a chat
postpones the stop. A container can still sleep; the next scoped call starts it
again, and the record and the index stay. The container file system is not
persistent across a sleep.

`wrangler dev --local` gives a working container TCP port to one container per
Worker process (issue #1221). Two sandboxes cannot run locally. The real
runtime has no such limit, so the demo is a real deploy. `wrangler dev` is
useful for the page and the control probe only:

```bash
mise run build
printf '%s\n' 'OPENROUTER_API_KEY=test' > .dev.vars
wrangler dev --local
curl -s http://127.0.0.1:8787/api/probe
```

The one local sandbox works, but a second create fails. Use the deployed demo
for the count and the three tabs.

## Files

| File | What it holds |
|---|---|
| `src/lib.rs` | The Worker entry, the effect bundle and the reused DO classes. |
| `src/api.rs` | The control API under `/api/`. |
| `src/sandbox.rs` | The Connect JSON client of the sandbox service. |
| `src/agent.rs` | The model paths. |
| `src/container_agent.rs` | The client of the selected container model route. |
| `guest-services.json` | The declared program, loopback endpoint, and permitted calls. |
| `agent-serve.json` | The native model settings. |
| `src/page.rs` | The page, served from `foundation_http::wasm`. |
| `src/config.rs` | Every var and limit, with its default. |
| `static/index.html` | The page. Plain HTML and JavaScript; no framework. |
| `Dockerfile` | The container image. |
| `wrangler.toml` | The Worker, the three DO bindings, the AI binding and the container. |
| `mise.toml` | The `deploy`, `test` and `destroy` tasks. |
| `test/live.sh` | The live end-to-end proof. |

## Troubleshooting

- **The deploy says the token is not authorized.** The token needs Workers
  Scripts Edit and Containers Edit. A Workers AI token alone cannot deploy.
- **The container image build says `docker-credential-osxkeychain` is
  missing.** The Kiri runtime is the Docker runtime. Put `$HOME/.kiri/bin`
  first in `PATH`, use the `kiri` context, and use a Docker config without
  `credsStore`. The old OrbStack link at `/usr/local/bin/docker` is broken.
- **The container image build fails.** Start Docker, then run
  `mise run deploy` again.
- **The OpenRouter tab shows `the Worker secret OPENROUTER_API_KEY is not
  set`.** Run `printf '%s' "$OPENROUTER_API_KEY" | wrangler secret put
  OPENROUTER_API_KEY --config wrangler.toml`, then open the tab again.
- **The Workers AI tab fails.** The account must have Workers AI enabled and
  the `AI` binding. Check the model id in `WORKERS_AI_MODEL`.
- **The count does not rise by two.** The maximum is `MAX_SANDBOXES` (default
  3). Destroy a sandbox first.

### Serve agent RPC behind authenticated Cloudflare container ingress

Use the [product container manifests](product-container/) when a Worker calls the native model service through `ContainerHandle::fetch`.
The registrar starts the model service on port 8080 inside the container.
The service manifest enables `ingress_http1` and selects `ingress_bearer`.
The default ingress protocol for other manifests is HTTP/2.

The third image in the four-image build contains the native `ai_agentrpc` binary and the declared GGUF model.
Place the Linux AMD64 registrar binary in the product build context as `ewe-registrar`.
For example, build the fourth image from your local agent image.

```sh
docker build --build-arg AGENT_IMAGE=local/model-agent:1 \
  --tag local/model-container:1 product-container
```

Configure the project Worker to inject the `EWE_AGENT_UPSTREAM_TOKEN` secret when it starts the container.
The Worker sends that same secret as a bearer credential on each private agent request.
Keep the secret in the execution project. The image contains only its environment variable name.
