---
feature: "Google Cloud Run demo: two agent services and a native client"
status: "local and live acceptance verified"
priority: "high"
model: "sonnet"
phase: "3"
depends_on: ["00-live-proof"]
crates: ["foundation_sandbox", "foundation_ai_agentrpc", "foundation_connectrpc"]
---

# Feature 07: Two Cloud Run agent services

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Command-line interface (CLI); Google Cloud Platform (GCP); Hypertext
Transfer Protocol (HTTP); Transport Layer Security (TLS).

## 1. Goal

An example under `examples/` deploys two Google Cloud Run services.
Each service runs the native agent host with `ai_agentrpc serve`.
A local client sends each service one chat turn. Each service calls OpenRouter for its reply.

This demonstrates a native client that reaches two remote agent services over the public network.

## 2. What it shows

| Part | Where it runs | What it does |
|---|---|---|
| Client | The operator's machine | Lists the model at each service, sends each service a turn, and prints both answers |
| Amber | First Cloud Run service | Calls OpenRouter from the native agent host |
| Indigo | Second Cloud Run service | Calls OpenRouter from a separate native agent host |
| Image | Artifact Registry | The static `ai_agentrpc` binary on a slim Linux base that listens on `$PORT` |

Each service has its own address, its own application token, and its own agent session.

## 3. The contract

- **Transport.** Cloud Run terminates TLS. Deploy with `--use-http2` to send HTTP/2 to the native service.
  The client uses Connect over HTTPS through the ingress.
- **Auth.** Cloud Run checks a Google identity token in `X-Serverless-Authorization`.
  Each service holds its own `EWE_SLAVE_TOKEN` in Secret Manager.
  The client sends that token in `Authorization`. The host rejects missing or incorrect tokens.
- **Model.** Each service keeps `OPENROUTER_API_KEY` in Secret Manager.
  The agent makes model requests to `https://openrouter.ai/api/v1`.
- **Streaming.** A turn streams over the single response; Cloud Run allows it with no
  change. Set the request timeout (`--timeout`) from configuration, default 300 s.
- **Scale.** `--min-instances=0`, `--max-instances=1` per service. The minimum permits idle services to scale to zero.

## 4. Files

| File | Content |
|---|---|
| `Dockerfile` | Static `ai_agentrpc` binary from the musl build, non-root user, `$PORT` |
| `deploy.sh` or `mise.toml` | `deploy` (build, push the image, deploy both services, print both URLs), `test` (one turn per service), `destroy` (delete both services and the image) |
| `test/live.sh` | Reads both URLs and tokens, sends one turn to each, asserts a non-empty answer that names the provider, then the destroy path |
| `README.md` | What it shows, prerequisites (an authenticated `gcloud`, billing, the APIs), the `mise run` commands, both URLs, the cost, and how the native client connects |

`mise run deploy` in the example directory is the whole redeploy.

## 5. Tests

| Test | Oracle |
|---|---|
| `test/live.sh` one turn per service | each answer is non-empty and names OpenRouter |
| a call without the token | `Unauthenticated` |
| `destroy` | conservation: neither service exists afterwards |
| the native client run | prints two different answers, one per service |

## 6. Done when

- `mise run deploy` deploys both services from a clean checkout and prints both URLs.
- `test/live.sh` passes, and `destroy` leaves nothing behind.
- The README lets a reader deploy and use it from that file alone.
- Both URLs are in `progress.md` and in the report to the owner.

## Approved implementation update

Reuse the saved Cloud Run example and the current native agent Remote Procedure Call (RPC) host.
Each service runs `ai_agentrpc serve` and uses a separate application bearer token.
Use an independent model session on each service. Keep the OpenRouter key on the services.
Use an authenticated Cloud Run ingress. Cloud Run validates the caller identity token.
The native host validates the application bearer token after the ingress forwards the request.
Use HTTPS outside Cloud Run. Use unencrypted HTTP/2 only between the ingress and each service.

The local acceptance check starts two separate services on a private Docker network.
An ingress fixture requires an invocation credential before it forwards each request.
The two services accept only their own application tokens and stream different test replies.
This local check uses a local model fixture and does not need Google Cloud billing or an OpenRouter key.

The deployment script uses Google Cloud CLI and checks ownership before cleanup.
Use the owner-selected billed project for the live acceptance check.
A live run verifies the two service URLs, both streams, authentication at both layers, and resource removal.

## Verified outcome

The native client sends a streamed turn to each protected service.
Both live services return distinct OpenRouter answers.
The check rejects missing ingress credentials and swapped application credentials.
The run deletes the two services and its supporting resources.
[Cloud Run verification record](../../progress.md#feature-07-two-agent-services-on-google-cloud-run).
