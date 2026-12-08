# Two model services on Cloud Run

A local client sends one turn to each of two Cloud Run services.
Each service runs the native agent host and sends model requests to OpenRouter.
The native host accepts Hypertext Transfer Protocol version 2 (HTTP/2) from Cloud Run.
Cloud Run terminates Transport Layer Security (TLS).
The client verifies each service certificate and sends two credentials over TLS.
Cloud Run checks a Google identity token. The service checks its own application bearer token.
The same non-root container image runs both services.

## Prerequisites

- Use a billed Google Cloud project with Cloud Run, Artifact Registry, and Secret Manager enabled.
- Sign in with the Google Cloud command-line interface (CLI).
- Use a dedicated runtime service account. The service account gets access to the three secrets for this deployment.
- Install Docker with Buildx and the repository Rust toolchain. Use a local Docker Engine.
- Use a Google identity authorized to invoke both private services.
- Use an OpenRouter key with access to the model you choose.

The deployment uses a dedicated image repository and three secrets.
The service instances scale to zero and have a maximum of one instance each.
Cloud Run execution, image storage, secret storage, and OpenRouter requests can incur charges.
Cloud Run ingress requires a Google identity token in `X-Serverless-Authorization`.
The native host uses the separate application token in `Authorization`.
Cloud Run sends HTTP/2 to the container without TLS. Keep the container behind that ingress.

## Build the Linux program

On an AMD64 Linux build host with the repository Rust toolchain:

```bash
sudo apt-get install -y clang cmake lld musl-tools pkg-config protobuf-compiler
rustup target add x86_64-unknown-linux-musl
musl_libs=$(mktemp -d)
cp /usr/lib/x86_64-linux-musl/libdl.a "$musl_libs/"
RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes -C target-feature=+crt-static" \
  CC_x86_64_unknown_linux_musl=musl-gcc \
  cargo rustc --locked --profile agent --target x86_64-unknown-linux-musl \
  -p foundation_ai_agentrpc --no-default-features --features multi --bin ai_agentrpc \
  -- -L "native=$musl_libs"
unlink "$musl_libs/libdl.a"
rmdir "$musl_libs"
target=$(cargo metadata --locked --no-deps --format-version 1 | jq -r .target_directory)
export EWE_AGENT_RPC_BIN="$target/x86_64-unknown-linux-musl/agent/ai_agentrpc"
```

## Test locally

Run the local check from this example directory with a local Docker Engine.

```bash
./test/local.sh "$EWE_AGENT_RPC_BIN"
```

The check starts two agent containers and two model fixtures on a private network.
A loopback HTTPS ingress forwards only requests with its expected invocation tokens.
Each service rejects the other service's application token.
The test verifies two distinct streamed answers and removes its containers, image, and network.
This check needs no billing project or provider key.

## Deploy and test

Run these commands from this example directory in Bash.
Use a new deployment identifier for each pair of services.
Use the secret prompts or load values from your credential manager.

```bash
export EWE_PROJECT='your-project'
export EWE_REGION='us-central1'
export EWE_RUN_ID="sample-$(openssl rand -hex 4)"
export EWE_SERVICE_ACCOUNT='demo-runtime@your-project.iam.gserviceaccount.com'
export EWE_CALLER='demo-caller@your-project.iam.gserviceaccount.com'
export EWE_INVOKER="serviceAccount:$EWE_CALLER"
export EWE_MODEL_ID='mistralai/mistral-small-3.2-24b-instruct'
export EWE_REQUEST_TIMEOUT=300
export EWE_MAX_TOKENS=128
export EWE_TOKEN_A=$(openssl rand -hex 32)
export EWE_TOKEN_B=$(openssl rand -hex 32)
read -rsp 'OpenRouter key: ' OPENROUTER_API_KEY
export OPENROUTER_API_KEY
printf '\n'
./deploy.sh deploy
unset OPENROUTER_API_KEY
```

Copy the two service URLs from the deployment output.
The first URL belongs to the amber service. The second belongs to the indigo service.
A new invoker grant can take time to reach ingress.
If the test reports an ingress authorization error, retry after the grant takes effect.

```bash
export EWE_URL_A='https://first-service.run.app'
export EWE_URL_B='https://second-service.run.app'
export EWE_ID_TOKEN_A="$(gcloud auth print-identity-token \
  --impersonate-service-account "$EWE_CALLER" --audiences "$EWE_URL_A" --include-email)"
export EWE_ID_TOKEN_B="$(gcloud auth print-identity-token \
  --impersonate-service-account "$EWE_CALLER" --audiences "$EWE_URL_B" --include-email)"
./deploy.sh test
./deploy.sh destroy
unset EWE_TOKEN_A EWE_TOKEN_B EWE_ID_TOKEN_A EWE_ID_TOKEN_B
```

The same commands are available as `mise run deploy`, `mise run test`, and `mise run destroy`.

Use an identity with the Service Account Token Creator role on `EWE_CALLER`.
Scope that grant to the caller service account.
The live check first verifies that both ingress addresses reject unauthenticated requests.
The client then checks for typed `Unauthenticated` responses without the correct application token.
It then lists the model configured at each service and prints text as the service sends it.
The client checks that both answers mention OpenRouter and that their text differs.
The destroy command checks ownership labels before removal and verifies the services, secrets, and image repository are gone.

If deployment stops after it creates resources, run `./deploy.sh destroy` with the same deployment identifier.

[Google Cloud service invocation](https://docs.cloud.google.com/run/docs/authenticating/service-to-service)
