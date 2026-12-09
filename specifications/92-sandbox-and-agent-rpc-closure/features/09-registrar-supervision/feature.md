---
feature: "Registrar supervision: manifest services, endpoints and probes"
status: "verified on the integration branch"
priority: "high"
model: "sonnet"
phase: "2"
depends_on: ["08-ai-agentrpc-rename-and-layering"]
crates: ["foundation_registrar", "foundation_installer"]
---

# Feature 09: The registrar starts, probes, keeps and stops declared services

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Hypertext Transfer Protocol (HTTP); JavaScript Object Notation (JSON);
Tom's Obvious Minimal Language (TOML); Transmission Control Protocol (TCP); Unix domain
socket (UDS).

## 1. Goal

The manifest declares the processes that must run. The registrar starts them, probes them,
keeps them alive and stops them in order. This is the sidecar's job, and it is the job
spec 82 recorded as an open question.

`agent-slave` keeps its own job: run a program on request, stream its output, watch or kill
it, and read and write files. It is not a supervisor and it knows no models.

## 2. The manifest becomes format-neutral

Spec 78 defines a JSON manifest today; `ManifestView::parse` uses `serde_json` only.

- **TOML is the default.** A reader looks for `manifest.toml`, then `manifest.json`.
- **JSON stays valid.** Both files map to one schema; one parser serves the installer and the
  registrar.
- **The version stays explicit.** `manifest_version = 2` marks the schema with `services`.
  A reader refuses an unknown version with a typed error and a clear message.

## 3. The entry extension

Each entry gains an optional `services` list. A service is one process the registrar keeps
running.

```toml
[[entries.services]]
name = "ai-agentrpc"
command = ["/usr/local/bin/ai_agentrpc", "serve", "--config", "/etc/ewe/model.toml"]
user = "ewe"
cwd = "/workspace"
env = { EWE_MODEL_DIR = "/models" }
restart = "on-failure"
log_cap_bytes = 1048576

[[entries.services.endpoints]]
kind = "unix"
path = "/run/ewe/ai-agentrpc.sock"

[[entries.services.endpoints]]
kind = "tcp"
address = "0.0.0.0:8080"

[entries.services.startup]
exec = ["/usr/local/bin/ai_agentrpc", "check"]
every = "500ms"
failures = 60

[entries.services.readiness]
http = "http://127.0.0.1:8080/healthz"
every = "250ms"
timeout = "2s"

[entries.services.liveness]
tcp = "127.0.0.1:8080"
every = "5s"
failures = 3
```

| Field | Meaning | Default |
|---|---|---|
| `name` | Unique in the entry | required |
| `command`, `user`, `cwd`, `env` | The process and its identity | the entry's values |
| `endpoints` | A list of `unix` paths or `tcp` addresses; any number, or none | empty |
| `startup`, `readiness`, `liveness` | Probes with the semantics of spec 82 | none |
| `restart` | `never`, `on-failure`, `always` | `on-failure` |
| `log_cap_bytes` | The cap of the captured log | 1 MiB |
| `backoff_min`, `backoff_max` | The restart delay bounds | 200 ms, 30 s |

**No token and no TLS between services in one container.** The container is the trust
boundary. A token stays only on the external edge, Worker or DO to `agent-slave`.

## 4. The registrar behaviour

1. **Start** each service with its identity, then run the startup probe until it passes or
   the failure budget is spent. A service that never passes startup is `NOT_STARTED`.
2. **Probe** liveness and readiness on their periods, and report the state and every endpoint.
3. **Keep**: a liveness failure restarts the service with exponential backoff between the two
   bounds; readiness resets until startup passes again.
4. **Stop** in reverse start order: signal, wait the grace, then kill; reap every child.
5. **Never leak**: each child is reaped, each log is bounded, and the exit reason and restart
   count are reported.

## 5. Behaviour the tests must prove

| # | Scenario | Given | When | Then |
|---|---|---|---|---|
| B1 | A service starts | a manifest with one service | the registrar starts | the process runs and readiness is reported |
| B2 | A slow start fails at the budget | a startup probe that never passes | the budget is spent | the state is `NOT_STARTED` and the reason is reported |
| B3 | A liveness failure restarts | a service that dies twice | liveness fails | two restarts, delays of 200 ms then 400 ms |
| B4 | Readiness does not restart | a service that fails readiness | readiness fails | the process stays; the state is `NOT_READY` |
| B5 | Stop is orderly | three services, one that ignores the signal | stop runs | reverse order, grace, then kill; no child survives |
| B6 | Endpoints are reported | a service with a unix and a tcp endpoint | the report is read | both appear with path and address |
| B7 | An old JSON manifest still loads | a version 1 JSON file | the registrar parses | it loads with no services and no error |
| B8 | TOML and JSON give the same view | the same manifest in both formats | both parse | the views are equal |

## 6. Tests, drivers and oracles

| Test | Kind | Driver | Oracle |
|---|---|---|---|
| B1 to B8 | BDD, one test per row | `FakeProcessDriver` (start, kill, report) and `FakeProbe`; a fake clock | expected outcome |
| `toml_and_json_round_trip` | property (proptest) | generated manifests with services, endpoints and probes | identity: `parse_toml(text) == parse_json(to_json(parse_toml(text)))` |
| `supervisor_state_machine` | property (proptest) | generated event sequences (start, pass, fail, die, stop) | stateful model: the reported state follows the model at every step |
| `backoff_bounds_hold` | property (proptest) | generated failure counts | the delay is monotone and inside `[backoff_min, backoff_max]` |
| `validation_rejects_bad_entries` | fault injection | malformed services: no command, duplicate name, bad endpoint kind | typed error names the path, as spec 78 requires |
| `no_child_survives_stop` | conservation | a real child that ignores `SIGTERM`, on Linux | no process remains after the grace and kill |
| the existing registrar and installer suites | no regression | — | every test passes |

Proptests use a seed file in the repository, so a failure replays.

## 7. Verify

```bash
cargo test -p foundation_registrar --profile uat
cargo test -p foundation_installer --profile uat
cargo test -p foundation_registrar --features "testing" --profile uat supervisor
cargo clippy -p foundation_registrar -p foundation_installer --all-targets --profile uat --no-deps -- -D warnings
cargo fmt -p foundation_registrar -p foundation_installer -- --check
```

The real-child test runs on Linux; macOS and Windows use the fake driver and say so.

## 8. Done when

- The manifest accepts TOML and JSON, with `services`, `endpoints` and the three probes, and
  refuses an unknown version with a typed error.
- The registrar starts, probes, restarts, reports and stops declared services.
- The BDD, property, model-based, fault and conservation tests pass.
- `agent-slave` keeps its program job and gains no supervisor code.
