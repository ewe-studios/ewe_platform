---
id: scenario-parity
trigger: after-story
order: 03
scope: every feature in the story
severity: high
---

# Check 03. Every scenario passes a Rust test

Each feature document gives the complete Gherkin scenario titles in its executable specification table.
Use the columns `Scenario` and `Rust test`.
Put each full test name in backticks, including the module name.
Use a different test for each scenario.

The check runs the `gpui_rendering` Rust integration test target from the `ui_todo` package.
The target uses `examples/ui_todo/tests/gpui_rendering.rs`.
The file declares an `ewe_specs` specification and the scenario methods.
A test name in the table must match its method name and the name that the test harness reports.
Each mapped test must pass.
A test in this target without a mapping also fails the check.

## Command

Run from the repository root.

```bash
bash .workbenches/ewe_desktop_ui/checks/03-scenario-parity/check.sh \
  .workbenches/ewe_desktop_ui/stories/01-shared-desktop-view
```

## Expected result

The Rust test result shows one pass for each scenario and zero failures, ignored tests, or filtered tests.
The check prints the number of verified feature documents and exits with status `0`.

## Failure conditions

- The story has no feature documents, or a feature document has no Gherkin scenarios.
- A scenario has no steps, or its Rust test mapping is absent, invalid, or repeated.
- An executable specification contains a code block in a language other than Rust.
- Cargo cannot build or run the target, or the target has no passing tests.
- A mapped test is absent, ignored, filtered, or fails.
- A successful test has no mapping.

Record the command, its exit status, and the full output.
