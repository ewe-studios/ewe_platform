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
Declare the specification and scenario methods in the entry point or in files that it includes or declares as modules.
The check follows `include!("filename.rs");`, `mod name;` (`name.rs` or `name/mod.rs`) and `#[path = "..."] mod name;`, recursively from the entry point.
It skips a module file that does not exist and does not fail on it; Cargo reports that error.
An async scenario can place `#[tokio::test]` or `#[valtron::test]` between `#[scenario]` and its method.
A test name in the table must match its method name and the name that the test harness reports.
A scenario method inside a module has that module path in its test name, for example `greeting_desktop::desktop::open_the_greeting_form`.
Each mapped test must pass.
Each feature needs a dedicated target. A test in that target without a mapping fails the check.

## Command

Run from the repository root.

```bash
bash .workbenches/ewe_desktop_ui/checks/03-scenario-parity/check.sh \
  .workbenches/ewe_desktop_ui/stories/<story-directory>
```

## Expected result

The Rust test result shows one pass for each scenario or example and zero failures, ignored tests, or filtered tests.
The check prints the number of verified feature documents and exits with status `0`.

## Failure conditions

- The story has no feature documents, or a feature document has no Gherkin scenarios.
- A scenario has no steps, or its Rust test mapping is absent, invalid, or repeated.
- An executable specification contains a code block in a language other than Rust.
- The acceptance registration is missing or differs from the Cargo target.
- Cargo cannot build or run the target, or the target has no passing tests.
- A mapped test is absent, ignored, filtered, or fails.
- A successful test has no mapping.

Record the command, its exit status, and the full output.
