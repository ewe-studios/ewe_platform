---
feature: "Registrar service supervision and endpoints"
status: "pending"
priority: "high"
model: "sonnet"
phase: "1"
depends_on: ["00-live-proof"]
crates: ["foundation_registrar", "foundation_installer"]
---

# Feature 08: The registrar starts, probes, keeps and stops declared services

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Hypertext Transfer Protocol (HTTP); JavaScript Object Notation (JSON);
Transmission Control Protocol (TCP); Unix domain socket (UDS).

## 1. Goal

The manifest declares the services an image or a host must run. The registrar sidecar
(spec 82) starts them, probes them, keeps them alive and stops them in order. This is the
sidecar's job. `agent-slave` keeps its job: run programs on request, read and write files,
and stop the sandbox. It does not become a supervisor and it gets no model mode.

## 2. Why the registrar and not the slave

Spec 78 already defines a manifest with `entries` and `probes`, and spec 82 already runs
startup, liveness and readiness probes with Kubernetes semantics. The missing parts are:

- the entry does not declare its **endpoints**, so a caller cannot find the service;
- the registrar **observes and reports** but does not start, keep or restart a service
  (open question 1 in spec 82);
- no **orderly stop** of declared services, and no configuration for probes, restart
  backoff or log caps.

The slave already has the transport, the token rule and the control RPC. Adding supervision
to it would duplicate the registrar and change what the slave is.

## 3. The manifest extension (spec 78, version 2)

Each entry gains one optional `services` list. A service is one process the registrar keeps
running.

```json
"services": [{
  "name": "agent-rpc",
  "command": ["/usr/local/bin/agent-rpc", "serve", "--model", "gemma-3-270m-q4"],
  "user": "ewe",
  "cwd": "/workspace",
  "env": {"EWE_MODEL_DIR": "/models"},
  "endpoints": [
    {"kind": "unix", "path": "/run/ewe/agent-rpc.sock"},
    {"kind": "tcp", "address": "127.0.0.1:8080"}
  ],
  "startup":   {"exec": ["/usr/local/bin/agent-rpc", "check"], "every": "500ms", "failures": 60},
  "readiness": {"http": "http://127.0.0.1:8080/healthz", "every": "250ms", "timeout": "2s"},
  "liveness":  {"tcp": "127.0.0.1:8080", "every": "5s", "failures": 3},
  "restart":   "on-failure",
  "log_cap_bytes": 1048576
}]
```

| Field | Meaning | Default |
|---|---|---|
| `name` | The service name, unique in the entry | required |
| `command` | The program and its arguments | required |
| `user`, `cwd`, `env` | The process identity and environment | the entry's values |
| `endpoints` | A list of `unix` paths or `tcp` addresses; any number, or none | empty |
| `startup`, `readiness`, `liveness` | Probes with the semantics of spec 82 | none |
| `restart` | `never`, `on-failure`, `always` | `on-failure` |
| `log_cap_bytes` | The cap of the captured log | 1 MiB |

**No secret between services in one container.** The container is the trust boundary, so a
service endpoint takes no token and no TLS. The token stays on the external edge only:
Worker or Durable Object to `agent-slave`.

## 4. The registrar behaviour (spec 82)

1. **Start.** For each declared service: spawn it with its user, directory and environment,
   then run the startup probe until it passes or the failure budget is spent.
2. **Probe.** After startup, run liveness and readiness on their periods. Report each
   service and each endpoint through the registration report.
3. **Keep.** On a liveness failure, restart the service with exponential backoff between the
   configured minimum and maximum. A restart also resets readiness until the startup probe
   passes again.
4. **Stop.** On shutdown, signal each service in reverse start order, wait the grace, then
   kill it. The registrar exits only after every child has ended.
5. **Never leak.** A service's child process is reaped; its log is bounded by
   `log_cap_bytes`; the registrar writes the exit reason and the restart count.

Every limit above is a field with a documented default. Probe semantics reuse `ProbeSpec`
and the probe runner from `foundation_registrar`; this feature adds no second implementation.

## 5. Tests

| Test | Oracle |
|---|---|
| a service that starts slowly fails startup at the budget and is reported `NOT_STARTED` | expected outcome |
| a liveness failure restarts the service twice with growing backoff | stateful model |
| a readiness failure keeps the process but reports `NOT_READY` | expected outcome |
| stop signals in reverse order and reaps every child | conservation: no child survives |
| an endpoint list of two kinds is reported with its paths and addresses | identity |
| the entry with no services behaves as today | no regression |

## 6. Verify

```bash
cargo test -p foundation_registrar --profile uat
cargo test -p foundation_installer --profile uat
cargo clippy -p foundation_registrar -p foundation_installer --all-targets --profile uat --no-deps -- -D warnings
cargo fmt -p foundation_registrar -p foundation_installer -- --check
```

## 7. Done when

- The manifest accepts `services` with `endpoints` and the three probes, with a drift check.
- The registrar starts, probes, restarts and stops declared services, and reports them.
- A test proves each row of section 5.
- `agent-slave` has no supervisor code and no model mode.
- Recorded in spec 92 `progress.md`.
