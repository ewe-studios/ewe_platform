---
id: placement
trigger: workbench
order: 05
scope: every crate the workbench changes
severity: high
---

# Check 05: Test code stays in tests/

## Purpose

Fail when an executable specification, a protocol trait, a protocol driver, or
test state appears in a crate's `src/` directory.
The `src/` directory holds production code. The `tests/` directory holds the
executable specification.

## Falsifies

The claim that production code and test code are separate.

## Prerequisites

- The crate has a `src/` directory.
- The service trait, the domain types, and the production implementation live in `src/`.
- The protocol trait, the protocol driver, the spec, the DSL, and the test values live in `tests/`.

## Foundation reuse review

This review supplements the placement command. The command checks source placement only.

1. Read the [required architecture](../../WORKBENCH.md#required-foundation-architecture) and the feature plan.
2. Trace one case from registration through the real view, named action, host update and measured result.
3. Compare [Hello](../../../../backends/foundation_ui_native/tests/acceptance/hello/infra/drivers/web.rs) and [Greeting](../../../../backends/foundation_ui_native/tests/acceptance/greeting/infra/drivers/web.rs) before accepting a new driver.
4. Identify the library that owns each new capability. Verify a focused library test and a real consumer.
5. Check that a new browser profile isolates each case. Reopen only within the same case.
6. Check production and tools bundles separately. Production must run without the inspection bridge.
7. Reject duplicate servers, protocol clients, browser launchers, renderers and measurement scripts in examples.
8. Reject Rust module path overrides. Keep technical storage and network checks separate from story scenarios.
9. Record the tested host, mode, revision, command, result and evidence path. Record missing facts as unavailable.

For Gallery, run these searches from the repository root. Review all matches and inspect new files before staging.
A match identifies a review location. The searches cannot prove that the application uses the shared runtime.

```sh
rg -n '#\[path|include!\(' backends/foundation_ui_native/examples/ui_gallery -g '*.rs'
rg -n 'node:|Command::new\("node"\)|--remote-debugging|Runtime\.evaluate|Page\.navigate|DOM\.setFileInputFiles' backends/foundation_ui_native/examples/ui_gallery
rg -n 'foundation_browser|ServerStub|MediaHtmlRoute|render_index|observe_elements|FoundationUiBootstrap' backends/foundation_ui_native/examples/ui_gallery
```

Block release if the example bypasses a shared capability. List the missing capability and its owner in the handoff.

## Commands

```bash
python3 .workbenches/ewe_desktop_ui/checks/05-placement/check.py <crate-directory>
```

## Expected observation

- exit code `0`
- `checked <crate>/src; 0 problems`

## Failure meaning

A test marker is in `src/`:

- `#[scenario]` or `#[specification]`: move the spec to `tests/`.
- `struct *ProtocolDriver`: move the protocol driver to `tests/`.
- `trait *Protocol`: move the protocol trait to `tests/`.
- `is_signed_in`: move the test state to `tests/`.

The production service trait, its domain types, and its implementation stay in
`src/`. Do not move production code into `tests/` to satisfy this check.

## Evidence for the fresh agent

Return the command, the exit code, the full output, and the file that failed.
