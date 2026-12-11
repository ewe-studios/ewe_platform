# Deploy a Worker to a Cloudflare project

This guide describes the preview workload format. The current public package does not include this command path.

## Configure the project

Use an existing [named Cloudflare control plane](how-to-run-a-cloudflare-sandbox.md).
The project deploy plan owns the Worker publication authority and its credential.
Set the project authority address with the `SANDBOX_WORKER_AUTHORITY` binding.
Supply the control plane's credential through `SANDBOX_WORKER_AUTHORITY_TOKEN` in the project secret store.
The authority may run in a project-controlled container or on a project-controlled native server.
Each project has its own account scope, Worker name prefix and permitted tool versions.
The project operator installs provider credentials in the authority only.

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

For Rust, select `FROM ewe/Cloudflare:0.2.5`.
Supply the Rust source and lockfile.
Declare the generated JavaScript entry in `wrangler.toml`, for example `build/worker/shim.mjs`.
Install the required Rust toolchain and the project's Worker build tool on the client.
The client builds a private snapshot. The control plane verifies the module digests before publication.

## Deploy and remove the workload

Use the name of the control plane that the client already registered.

```sh
ewe_sandbox deploy --host sample-project --name hello-worker .
ewe_sandbox deploy fetch --host sample-project --name hello-worker /
ewe_sandbox stop --host sample-project --name hello-worker
```

The fetch output for the JavaScript example is `hello from the Worker`.
The stop command removes the selected workload from its project.
The tests build both recipe variants and verify the streamed bytes through the typed interface.
Hosted named publication and cleanup still need their acceptance receipt.
