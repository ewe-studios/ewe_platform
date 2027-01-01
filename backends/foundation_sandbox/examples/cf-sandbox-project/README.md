# Deploy two generic Cloudflare sandbox workloads

See the [operator how-to](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md) for direct commands and expected results.

Build and deploy two named workloads from one project. Each program is a shell script.
The Worker authenticates control requests. A Durable Object (DO) owns each sandbox and starts its container.
The container starts the sandbox slave, which runs the requested program.
The deployment plan binds only `SANDBOX` and `SANDBOX_INDEX`. It needs no model service or model credentials.

## What runs where

| Location | Action |
| --- | --- |
| Ubuntu AMD64 host with Kernel-based Virtual Machine (KVM) access | Build each native ext4 guest from its Sandboxfile. Export the disk and extract one executable. |
| Local Docker Engine with Linux AMD64 image support | Build two Open Container Initiative (OCI) images. Each build uses one extracted executable and the sandbox slave. |
| Cloudflare Workers and Containers | Deploy two control planes. Create a sandbox in each container, execute its program, and stop it. |

The Sandboxfile creates a native disk with a fourth extended file system (ext4). The export records a Secure Hash Algorithm 256-bit (SHA-256) checksum.
The build script checks the checksum and reads `/usr/local/bin/workload` with `debugfs` in read-only mode.
It checks that the file is regular and has mode `0755`.
The Docker build uses the extracted file. The ext4 disk and original source directory stay outside the Docker context.
This procedure copies one known file. The OCI image has its own base and sandbox slave entry point.

## Build the guest and Worker

Use a checkout with the portable image builder and the Cloudflare project deployment command.
The v0.0.8 release lacks the required project deploy command and matching Sandboxfile upload path.
The source build needs Rust and `protoc`. Use the matching source guest binary.
Follow the [Firecracker host setup](../firecracker-sandbox-demo/README.md) for KVM, networking, and Ubuntu build tools.

On the Ubuntu AMD64 build host, run from the platform checkout:

```bash
cargo build --locked -p foundation_sandbox --profile uat \
  --features cli,images,installer,deploy-cloudflare-cli --bin agent_sandbox
rustup target add x86_64-unknown-linux-musl
RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" cargo build --locked \
  -p foundation_sandbox --target x86_64-unknown-linux-musl --profile agent \
  --no-default-features --features cli,slave --bin agent_sandbox
target=$(cargo metadata --locked --no-deps --format-version 1 | jq -r .target_directory)
export PATH="$target/uat:$PATH"
export EWE_SANDBOX_SLAVE="$target/x86_64-unknown-linux-musl/agent/agent_sandbox"
work=$(mktemp -d)
export EWE_SANDBOX_CACHE_DIR="$work/cache"
export EWE_SANDBOX_STATE_DIR="$work/state"
export EWE_SANDBOX_DRIVERS=firecracker
agent_sandbox install --driver firecracker
sudo debootstrap --variant=minbase --include=ca-certificates \
  --keyring=/usr/share/keyrings/ubuntu-archive-keyring.gpg \
  noble "$work/root" https://archive.ubuntu.com/ubuntu/
cli=$(command -v agent_sandbox)
sudo env EWE_SANDBOX_CACHE_DIR="$EWE_SANDBOX_CACHE_DIR" "$cli" \
  image create --from-dir "$work/root" --size-mib 512 --tag cloudflare-project-base
sudo chown -R "$(id -u):$(id -g)" "$EWE_SANDBOX_CACHE_DIR"
backends/foundation_sandbox/examples/cf-sandbox-project/build-context.sh "$work/workloads"
```

Build the Worker bundle in the checkout. Install `worker-build` and the WebAssembly (Wasm) Rust target first.
Keep the generated JavaScript module beside its Wasm file.

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked worker-build
(cd infrastructure/sandbox_worker && worker-build --release . -- --locked --no-default-features --features entry)
bundle="$PWD/infrastructure/sandbox_worker/build/index.js"
```

The [Cloudflare setup guide](../../../../docs/sandbox.md#connect-to-cloudflare) describes the account and credential requirements.
Enable Workers and Containers and configure a `workers.dev` subdomain for the account.
Use the account identifier and a deployment application programming interface (API) token scoped to that account.
The token needs access to publish Workers, manage Containers, and obtain access to the container registry.
Set `CLOUDFLARE_ACCOUNT_ID` and load `CLOUDFLARE_API_TOKEN` from your credential store.
Each deployment gets a separate, temporary sandbox token in `SANDBOX_TOKEN`. The guest does not receive the deployment token.

## Use Wrangler build output

Register `preview` in the generated project first. Run these commands from that project directory.
The project plan generates Wrangler configuration for the built Worker module.
The generated configuration uses a qualified registry reference for the local Docker tag.

```bash
cargo run -- tasks wrangler-config preview --worker-main "$bundle" \
  --guest-image ewe-sandbox-guest:local > "$work/wrangler.toml"
npx --yes wrangler@4.168.0 deploy --config "$work/wrangler.toml" \
  --dry-run --containers-rollout none \
  --outdir "$work/wrangler" --outfile "$work/worker.multipart"
cargo run -- tasks deploy preview --wrangler-output "$work/worker.multipart" \
  --guest-image ewe-sandbox-guest:local --token-file /path/to/preview.token
```

Set `--worker-main` on the deploy command when the archive entry uses a name other than `index.js`.
The Rust task checks the bundle against the same plan and publishes the verified modules.
The plan supplies the container image, routes, migrations, and secret references.

## Run the disposable preview check

Run from the platform checkout with the same environment. The script uses the local Docker Engine.
It creates a private project, registers `greeting` and `report`, and calls the Rust project deploy task with each image.
It discovers the confirmed Worker addresses and passes the matching token file to every control command.
Each Worker starts the container image bound by its deployment plan.
The create command uses the logical image name `sandbox` on that Worker.
Use a test account or an account approved for these disposable resources.

```bash
backends/foundation_sandbox/examples/cf-sandbox-project/verify-preview.sh "$work/workloads" "$bundle"
```

The check requires these two program responses:

```text
Hello from the greeting deployment.
The report deployment is ready.
```

It also checks that the lists contain different sandbox identifiers and that each control plane rejects the other token.
On exit it stops its sandboxes and removes its Workers, container applications, and registry image tags.
It checks that those cloud resources are absent. It then removes its local images and private registry files.
The preview script leaves the build outputs in `$work` for inspection.

The [project registry instructions](../../../../docs/sandbox.md#register-project-deployments) show the individual commands for persistent deployments.
To follow those instructions, copy this example's `deploy.rs` over the generated `src/tasks/deploy.rs`.
Use the project name `generic-cloudflare`, two separate names, and a different image and token file for each name.
The preview script uses random provider names. Keep your own persistent names when you run the commands individually.
