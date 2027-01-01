# Run one agent on two container-local listeners

Use this setup when two applications in one Linux container need the same agent instances.
One application connects through a Unix domain socket, a local endpoint with filesystem permissions.
The other uses Transmission Control Protocol (TCP) on the container loopback address.

## Configure the agent

Start with the service manifest that already selects your model.
Add the following fields to that manifest.

```json
{
  "bind": "127.0.0.1:8080",
  "unix_socket": "/run/ewe/ai-agentrpc.sock",
  "token_policy": "loopback_plaintext"
}
```

Create `/run/ewe` for the service account when you prepare the container.
Give that account exclusive access to the directory.
The agent creates its socket with mode `0600`.
Each local client that uses the socket runs as the service account.

## Start the service

Use one service entry in the registrar manifest.
Set its command to `["ai_agentrpc", "serve", "--manifest", "/etc/ewe/agent.json"]`.
Declare both endpoints in the same entry.

```json
"endpoints": [
  { "kind": "unix", "path": "/run/ewe/ai-agentrpc.sock" },
  { "kind": "tcp", "address": "127.0.0.1:8080" }
]
```

Run the registrar inside the container.

```sh
ewe-registrar supervise --manifest /etc/ewe/registrar.json
```

## Check that both clients see the same instance

Run these requests inside the container. Replace `my-model` with the model name from the agent manifest.

```sh
curl --fail --unix-socket /run/ewe/ai-agentrpc.sock \
  --json '{"name":"shared","model":"my-model"}' \
  http://localhost/ewe.agent_rpc.v1.AgentService/CreateInstance

curl --fail --json '{}' \
  http://127.0.0.1:8080/ewe.agent_rpc.v1.AgentService/ListInstances
```

The second response contains `shared`.
Stop the registrar normally. The agent closes both listeners and removes its socket.
