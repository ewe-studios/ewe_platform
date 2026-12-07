# Agent server

The `ai_agentrpc` program serves models through the agent remote procedure call
(RPC) service. The service reports its models and devices through
`GetCapabilities`.

Start the server with `ai_agentrpc serve --manifest service.json`. You can also
put the JavaScript Object Notation (JSON) configuration in
`EWE_AGENT_RPC_MANIFEST` and run `ai_agentrpc serve`.

This configuration serves an OpenRouter model on the local machine.

```json
{
  "bind": "127.0.0.1:7443",
  "state_dir": "./agent-state",
  "token_policy": "loopback_plaintext",
  "model": {
    "kind": "api",
    "name": "assistant",
    "provider": "openrouter",
    "model_id": "google/gemma-3-27b-it",
    "api_key_secret": "OPENROUTER_API_KEY"
  }
}
```

Set the key in the environment variable named by `api_key_secret`.
The `loopback_plaintext` policy accepts callers on a loopback address.
The `mtls` policy requires mutual Transport Layer Security (TLS).
The `signed_access` policy also accepts a signed access token.

Use this model entry to load a local GGUF model file. Build the server with
the `gguf` feature to use this entry. Use `cpu`, `gpu`, or `metal` for the
device. Relative paths start at the process working directory.

```json
{
  "kind": "gguf",
  "name": "local",
  "path": "./models/local.gguf",
  "device": "cpu"
}
```

## Restart with migrated keys

For mutual Transport Layer Security (mTLS), the server can read sealed keys
from its state directory. Use the same directory for `keys migrate` and
`serve`. Set `kek_file` in the serve manifest to the secret file used by the
migration, or configure a default native key encryption key (KEK) source.
Keep the existing certificate authority and trusted-client database in the
state directory.
