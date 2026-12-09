# Feature 09. Supervise declared services

The registrar owns the processes for one manifest entry.
The owner approves the feature and its tests on December 7.

## Terms

| Term | Meaning |
| --- | --- |
| Manifest | A file that declares a deployment and the services it needs. |
| Startup probe | A check that confirms the process starts within its budget. |
| Readiness probe | A check that reports whether a process can accept work. |
| Liveness probe | A check that detects when a running process needs a restart. |
| Restart delay | The time between a failure and the next allowed start. |

## Process lifecycle

```mermaid
stateDiagram-v2
    [*] --> Starting
    Starting --> Running: Startup succeeds
    Starting --> NotStarted: Startup budget expires
    Running --> NotReady: Readiness fails
    NotReady --> Running: Readiness succeeds
    Running --> RestartDelay: Liveness fails and policy permits restart
    NotReady --> RestartDelay: Liveness fails and policy permits restart
    RestartDelay --> Starting: Delay expires
    Running --> Stopping: Owner stops the entry
    NotReady --> Stopping: Owner stops the entry
    Starting --> Stopping: Owner stops the entry
    RestartDelay --> Stopping: Owner stops the entry
    Stopping --> [*]: All children exit
```

Readiness changes the service report. The restart policy controls process replacement.

## Worker brief

1. Inspect the installer and registrar entry points and their shared manifest types.
2. Preserve version 1 files in JavaScript Object Notation (JSON).
3. Parse version 2 in JSON and Tom's Obvious Minimal Language (TOML) with one schema.
4. Prefer the TOML file when both files exist.
5. Report the field path for invalid declarations and the version for unknown formats.
6. Start each declared service with its configured identity, command, environment, and working directory.
7. Apply the startup, readiness, and liveness checks through the existing host interfaces.
8. Report each endpoint and service state. Honor configured log limits and restart delays.
9. Stop children in reverse start order. Enforce the configured grace period and reap each child.

The [original feature](../../../../../specifications/92-sandbox-and-agent-rpc-closure/features/09-registrar-supervision/feature.md) defines the fields, defaults, eight scenarios, and verification commands.
Run those scenarios through the public registrar and installer interfaces.
Check delay bounds with generated failure sequences. Replay failures from the recorded seed.
On Linux, run the real child test and confirm that all children exit.

## Integration

Use the serving command from feature 08 for the model service.
Keep model configuration in the model service.
The local container demonstration also needs transport from the Worker to the service.
[Container model host requirements](https://github.com/ewe-studios/ewe_platform/issues/1276)

## Manifest adapters

The shared infrastructure crate reads the file and checks the contract version.
It checks service declarations once for both formats.
The installer and registrar keep their existing checks for their own manifest fields.
A default lookup tries `manifest.toml` and falls back to `manifest.json` when it is absent.

## Local supervisor entry

Run `ewe-registrar supervise --manifest /etc/ewe/manifest.toml`.
Add `--entry` to select a service entry when the file declares more than one.
The supervisor emits one JSON report when a service state changes.
