# Deploy a Worker to a Cloudflare project

This guide describes the preview workload format. The current public package does not include this command path.

## Configure the project

On the native client, use an existing named personal Cloudflare control plane with Worker support. [Cloudflare setup](how-to-run-a-cloudflare-sandbox.md#reopen-a-personal-deployment)
Sign in with the owner session or use the saved owner token.
Set `CLOUDFLARE_API_TOKEN` on this client to authorize Worker operations in the registered account.
The selected account must allow the token to read the Worker subdomain and read, publish and remove Worker scripts.
The local Deployer uses this token at Cloudflare. The control plane uses its own saved caller credentials.
The control plane reserves one provider script for the verified project and deployment receipt.
The native client checks this reservation before it publishes the prepared modules.
Hosted verification of this command path remains open. [Feature 05 publication plan](../../../../../specifications/completed/100-sandbox-hosts-and-deployment/features/05-cloud-hosts/plan.md#personal-deployment-through-the-existing-control-plane)

## Prepare a source directory

For JavaScript, select the exact Wrangler version in `Sandboxfile`.

```text
FROM Cloudflare/wrangler:4.170.0
```

Use this `wrangler.toml` in the same directory.

```toml
name = "hello-worker"
main = "index.js"
compatibility_date = "2026-05-12"
```

Create `index.js` in that directory.

```javascript
export default {
  fetch() {
    return new Response("hello from the Worker");
  }
};
```

For JavaScript with WebAssembly, keep the Wrangler selector and add a separate module.
With the WebAssembly Binary Toolkit installed, make an example module in the source directory.

```sh
printf '%s\n' '(module (func (export "value") (result i32) i32.const 42))' > value.wat
wat2wasm value.wat -o value.wasm
```

Add the module rule to `wrangler.toml`.

```toml
[[rules]]
type = "CompiledWasm"
globs = ["**/*.wasm"]
fallthrough = true
```

Use this `index.js` for the WebAssembly example.

```javascript
import valueModule from "./value.wasm";

export default {
  async fetch() {
    const instance = await WebAssembly.instantiate(valueModule);
    return new Response(String(instance.exports.value()));
  }
};
```

For Rust, select the Cloudflare deployment crate version in the preview operator.
For the current preview source, use `FROM ewe/Cloudflare:0.4.0`.
Supply the Rust source and lockfile.
Declare the generated JavaScript entry in `wrangler.toml`, for example `build/worker/shim.mjs`.
Install the required Rust toolchain and the project's Worker build tool on the client.
The client builds a private snapshot. The control plane verifies the module digests before publication.

## Deploy and remove the workload

Use the name of the control plane that the client already registered.
The client reads the named workload formats from the authenticated host probe.
The host must accept the exact recipe in its preflight before the client starts the build.
An older probe can omit the format list. The client still checks the exact recipe with the host.
The client checks the prepared format again before it sends the upload.
If the advertised formats disappear when the client reconnects, deployment stops before upload.

```sh
ewe_sandbox deploy --host sample-project --name hello-worker .
ewe_sandbox deploy fetch --host sample-project --name hello-worker /
ewe_sandbox stop --host sample-project --name hello-worker
```

The fetch output for the JavaScript example is `hello from the Worker`.
The WebAssembly example returns `42`.
The stop command removes the selected workload from its project.
If provider cleanup fails during stop, repeat the same stop command.
The cleanup command removes other inactive candidates and lists pending receipt identifiers.
A pending receipt marks a provider upload that still needs confirmation.

```sh
ewe_sandbox deploy cleanup --host sample-project --name hello-worker
```

The deploy command reports the receipt identifier before the upload starts.
If the upload is interrupted, confirm that it has ended before you abandon its pending receipt.
Replace `RECEIPT_ID` with the pending identifier to cancel that candidate and remove it.

```sh
ewe_sandbox deploy cleanup --host sample-project --name hello-worker --abandon-receipt RECEIPT_ID
```

The control plane checks the candidate route before it selects the workload.
The route check has a deadline and stops when the caller cancels.
The control plane retries Cloudflare route errors 1022 and 1042.
An application response with status 404 reaches the service.
The route probe sends no authorization header. It does not follow redirects.
On 16 December 2026, the retained service tests on macOS covered retry, cancellation and timeout with a simulated endpoint.
If the route stays unavailable, deployment reports an error and removes the candidate.
An existing selected workload remains available after that error.

The tests build both recipe variants and verify the streamed bytes through the typed interface.
The local provider test checks destination and checksum rejection, active deployment verification, and safe cleanup.
A disposable hosted Worker reproduced the initial route error and then served the expected reply.
The application's own error page still returned status 404.
See the [provider receipt](../../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#hosted-worker-route-response).
The [hosted artifact receipt](../../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#hosted-prepared-worker-formats) records the WebAssembly and Rust responses.
The [paired hosted receipt](../../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#hosted-publication-check-on-20-december-2026) records the ordinary deployment path.

## Check named workload capabilities locally

On the Mac, use Node.js, Wrangler 4.170.0, and the preview sandbox Worker module.
Set `EWE_WRANGLER_BIN` to the Wrangler executable. Set `EWE_WORKER_MODULE_DIR` to the built module directory.
From the repository root, run:

```sh
node infrastructure/sandbox_worker/test/workload-capabilities.mjs
```

The Worker-only fixture advertises Rust, JavaScript, and JavaScript with a separate WebAssembly module.
The fixture with a configured container also reports its Linux architecture, image base, and entry programs.
The fixture with an invalid publication origin omits Worker formats. The test closes the local Workers when it ends.
The check passes on Apple Silicon with macOS 27.2.1 and Wrangler 4.170.0.

## Check the four source formats on two projects

Use the preview operator on the verification machine.
Register two empty disposable projects that support Python containers and Worker publication.
Give each project its own publication scope. Use its approved provider authorization on the native client.
Use the [remote program guide](../hosts/how-to-deploy-a-remote-workload.md) to prepare each Python source directory.
Prepare the other three source directories with the recipes above.

Make an `a` and `b` directory under a private fixture root.
In each, add the `python`, `js`, `js-wasm`, and `rust` source directories.
Each service responds at `/`. Set each `expected.txt` to its exact response.
Use different response text in the two projects for every format.
Set `EWE_NAMED_HOST_A` and `EWE_NAMED_HOST_B` to the two saved host names.
Set `EWE_NAMED_REGISTRY_A` and `EWE_NAMED_REGISTRY_B` to their separate client registry directories.
Use `CLOUDFLARE_API_TOKEN` when the same account authorization applies to both projects.
For separate authorization, set `EWE_NAMED_PROVIDER_TOKEN_A` or `EWE_NAMED_PROVIDER_TOKEN_B` for the corresponding project.
Set `EWE_NAMED_WORKLOAD_FIXTURES` to the fixture root.
The check selects the matching registry for each request, including cleanup.

```sh
bash backends/foundation_sandbox/examples/cf-sandbox-demo/test/named-workload-formats.sh
```

The check deploys each format with the same name on both hosts.
It confirms that the second host still responds after the first workload stops.
Expect four success lines and empty workload lists after the check.
Check both provider scopes for remaining test scripts.
For each test Worker name, run `ewe_sandbox deploy cleanup --host <host> --name <name>`.
Expect no pending test receipts.
Remove a project only when you create it for this check and its teardown is approved.

The [credential-free harness check](../../../examples/cf-sandbox-demo/test/named-workload-registries.sh)
runs in the local Worker check. It verifies registry and credential selection and cleanup after an interrupted run.

On macOS, local preparation passes with Wrangler 4.170.0 for JavaScript and JavaScript with a separate WebAssembly module.
The Rust adapter passes with `worker-build` 0.8.7 and the pinned lockfile.
Two optimized Rust fixtures use the same Cargo package name and version.
Each builds in its own source snapshot with the default target directory.
Each compiled fixture returns its own expected response. [Issue #2705](https://github.com/ewe-studios/ewe_platform/issues/2705)
The Kiri guest runs both private Python services and returns a different reply for each owner.
The local check rejects foreign requests and stops both services.
On 20 December 2026, both personal projects pass the live Python, JavaScript, split WebAssembly, and Rust checks on macOS.
The second project keeps serving when the first workload stops. Both lists end empty.
Provider readback finds no test Worker script. The named cleanup checks report no pending test receipt.
