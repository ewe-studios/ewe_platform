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
    "api_key_secret": {"kind":"worker_secret","name":"OPENROUTER_API_KEY"}
  }
}
```

Set the key in the environment variable named by `api_key_secret.name`.
The `loopback_plaintext` policy accepts callers on a loopback address.
The `mtls` policy requires mutual Transport Layer Security (TLS).
The `signed_access` policy also accepts a signed access token.

### Continue a model turn after disconnect

The default `cancel` policy stops an unfinished turn when the caller disconnects.
Set `"model_disconnect_policy": "continue"` in the native service manifest to keep accepted turns running.
For a Worker, set `AGENT_RPC_MODEL_DISCONNECT_POLICY` to `continue` in its configuration.
The setting applies to both `Chat` and `ChatStream`.

Submit a turn, wait until it starts, and disconnect the client.
The same instance can accept its next turn after the current turn ends.
The next turn reads the completed answer from the existing conversation.
The default native host keeps conversations in process memory.
The Worker keeps conversation history in the instance's Durable Object storage.
Execution limits and `DestroyInstance` still stop an active turn.
Native service shutdown stops turns that outlast the shutdown grace period.
The [local checks](tests/connect_stream_tests.rs) use a controlled model and a loopback listener.

### Migrate model secret references

Use the same reference object in a native service manifest and in the
`AGENT_RPC_MODELS` Worker variable. Keep the key in the host's secret source.

| Old value of `api_key_secret` | Replacement |
| --- | --- |
| `"OPENAI_API_KEY"` | `{"kind":"worker_secret","name":"OPENAI_API_KEY"}` |
| A string containing a Secrets Store reference | `{"kind":"secrets_store","binding":"MODEL_KEY"}` |

On a Worker, set the named Worker secret or configure the named Secrets Store
binding. On a native host, set the corresponding environment variable for either
reference kind. The identifier must start with a letter or underscore. Use only
ASCII letters, digits, and underscores. Both hosts reject strings and malformed
references before they read a model key.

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

## Enroll and refresh credentials

Use `ai_agentrpc serve` with the `signed_access` policy for new deployments that need access token refresh.
Enroll the client with its public key. The client proves that it owns the enrolled key on each `RefreshAccess` call.
Use the returned access token as the bearer credential.

The legacy embedded `AgentRpcServer` enrolls certificates for mutual TLS.
Existing certificate clients can continue to use that path. They do not need an access token.
Use the current native host when a deployment needs client key enrollment and token refresh.

## Restart with migrated keys

For mutual Transport Layer Security (mTLS), the server can read sealed keys
from its state directory. Use the same manifest for the service and migration.

```bash
ai_agentrpc keys migrate --manifest /etc/ewe/agent.json
ai_agentrpc serve --manifest /etc/ewe/agent.json
```

Set `state_dir` in the manifest. Set `kek_file` when you supply a key encryption
key (KEK) in a secret file. The program resolves these paths from the manifest
directory. An explicit `--state-dir` or `--kek-file` on the migration command
overrides that value. An explicit relative path uses the current directory.
The normal KEK source order applies when no file is set. An existing sealed
record can keep its old relative identifier if the configured file contains
the same key. Keep the certificate authority and the trusted-client database
in the state directory.
