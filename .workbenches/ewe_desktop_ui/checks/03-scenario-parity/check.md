---
id: scenario-parity
trigger: after-story
order: 03
scope: every feature in the story
severity: high
---

# Check 03: Every scenario has a test

## Purpose

Fail when a Gherkin `Scenario:` has no test, or a test has no scenario.
A scenario without a test is a claim with no evidence.

## Falsifies

The claim that every scenario in the story runs as a test.

## Prerequisites

- The feature documents and their executable specifications exist.
- Each test is a Rust `#[scenario]` function or a Python `test_*` function in the same file.

## Commands

```bash
python3 .workbenches/ewe_desktop_ui/checks/03-scenario-parity/check.py \
  .workbenches/ewe_desktop_ui/stories/<xx-story>
```

## Expected observation

- exit code `0`
- `checked <n> feature files; 0 problems`

## Failure meaning

- `scenario has no test`: add the test or remove the scenario.
- `test has no scenario`: add the scenario or remove the test.
- `scenario has no steps`: the scenario body is empty. Remove the scenario or add steps that assert.
- `scenario matches more than one test`: the names are too close. Rename one.
- `scenario and test names differ too much`: the names describe different things. Rename the test to the scenario.

The matcher compares tokens after it removes stop words, splits CamelCase, and stems common suffixes.
A score below `0.7` fails. The scenario and test names must be recognisably the same.

## Evidence for the fresh agent

Return the command, the exit code, the full output, and the count of feature files.
