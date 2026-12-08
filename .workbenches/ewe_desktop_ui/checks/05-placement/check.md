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
