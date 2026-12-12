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
Use a different test for each scenario or outline example.
For a scenario outline, add a mapping for each data row in every `Examples` table.
Write the complete outline title and then the row values in brackets.
List the values in column order, separated by a comma and a space.
For example, use `Open the same view on web and iOS [web]` for the row that contains `web`.

Register a Rust integration test in each feature's metadata.
Set `acceptance-source` to the repository-relative path of the Cargo test entry point.
Set `acceptance-package` to the Cargo package name and `acceptance-target` to its integration test target name.
The check verifies the registration against Cargo and runs each feature's target.
Declare the specification and scenario methods in the entry point or in files that it includes.
The check reads direct `include!("filename.rs");` calls for files in the same directory.
An async scenario can place `#[tokio::test]` or `#[valtron::test]` between `#[scenario]` and its method.
A test name in the table must match its method name and the name that the test harness reports.
Each mapped test must pass.
Each feature needs a dedicated target. A test in that target without a mapping fails the check.
One scenario can map to more than one host test. Repeat the scenario title and give the host test for each host.
Set `EWE_ACCEPTANCE_HOSTS` to a comma-separated list of the host modules that the machine can run.
The check skips the other host modules and reports their filtered tests.
Use `desktop,web` when only the native macOS window and Chromium are available.
Omit the variable to require every mapped host.

## Command

Run from the repository root.

```bash
bash .workbenches/ewe_desktop_ui/checks/03-scenario-parity/check.sh \
  .workbenches/ewe_desktop_ui/stories/<story-directory>

EWE_ACCEPTANCE_HOSTS=desktop,web \
  bash .workbenches/ewe_desktop_ui/checks/03-scenario-parity/check.sh \
  .workbenches/ewe_desktop_ui/stories/<story-directory>
```

## Expected result

The Rust test result shows one pass for each selected host test and zero failures or ignored tests.
Without `EWE_ACCEPTANCE_HOSTS`, it also shows zero filtered tests.
With `EWE_ACCEPTANCE_HOSTS`, the other host tests are filtered out and reported.
The check prints the number of verified feature documents and exits with status `0`.

## Failure conditions

- The story has no feature documents, or a feature document has no Gherkin scenarios.
- A scenario has no steps, or its Rust test mapping is absent or invalid.
- A selected host has no passing Rust test for a mapped scenario.
- An executable specification contains a code block in a language other than Rust.
- The acceptance registration is missing or differs from the Cargo target.
- Cargo cannot build or run the target, or the target has no passing tests.
- A mapped test is absent, ignored, filtered, or fails.
- A successful test has no mapping.

Record the command, its exit status, and the full output.
