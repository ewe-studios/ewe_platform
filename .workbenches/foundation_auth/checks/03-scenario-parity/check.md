---
id: scenario-parity
trigger: during-writing, after-feature, after-story, workbench
order: 03
scope: feature, story or workbench
severity: high
---

# Check 03. Every scenario has ordered executable steps

## Purpose

Check that each agreed Gherkin scenario has one matching executable scenario.
Check that it uses the named steps from the feature in order.

## Falsifies

The claim that each acceptance scenario has executable evidence for its context, action and expected result.

## Prerequisites

- Each feature has a fenced `gherkin` block with named scenarios.
- Each scenario has Given, When and Then in order. And and But continue the current phase.
- Each Rust scenario uses `#[scenario]`. Each Python scenario uses a `test_*` function or a supported parameterized specification.
- Each TypeScript scenario uses a named `test` or `it` registration with a callback.
- A scenario calls the named steps in order. Driver construction, input preparation and fixture setup occur outside the scenario.
- A Rust scenario can bind a local DSL before the first step. It borrows the existing shared DSL or driver from a specification field.
- The binding uses a constructor or struct literal. It makes no application call. Local type and step definitions are permitted.
- A Rust scenario has only an `&self` or `&mut self` parameter. An asynchronous scenario has one supported runtime attribute and awaits asynchronous steps.
- Use the confirmed runtime's supported test attribute. Recommend Valtron with `#[valtron::test]`. Use Tokio only after explicit selection.
- Each generated test gets a fresh driver or fixture. Synchronous scenarios have no runtime attribute.
- Resolve missing, conflicting or unsupported choices with the owner before generating asynchronous tests.
- For explicit smol selection, use `#[smol_potat::test]` with `ewe_specs` 0.5.0.
- The `smol::test` attribute is unsupported.

The checker recognizes these runtime attribute paths with `ewe_specs` 0.5.0: `valtron::test`, `tokio::test`, `async_std::test`, `actix_rt::test`, `actix_web::test`, `monoio::test`, `glommio::test` and `smol_potat::test`.
Check the selected runner and its attribute arguments against the installed version before generating tests.

See `.agents/ewe-skills/skills/letsbegin/story/spec-by-example/examples/rust.md` for lifecycle and runtime details.
- Each step resolves to a definition. The steps can use local methods or a shared domain-specific language (DSL).
- The Given step establishes or verifies context. The When step performs an action through the protocol driver.
- The Then step asserts the observable result. Include driver declarations, concrete driver implementations, and the code that obtains the result.

Keep only domain content in `features/<xx-feature>.md`.
Add the exact heading `## Executable specification` in the same story’s `plans/technicals/<xx-feature>/core.md`.
Keep platform-specific technical concerns and tests in sibling `mobile.md`, `desktop.md`, and `web.md` files only when needed.
Put all acceptance metadata, executable code and test mappings under this heading.
The section ends at the next second-level heading or the end of the file.
Put inline Rust, Python or TypeScript executable specifications in matching fenced code blocks in that plan.
For a separate source file, declare its repository-relative path in the plan.

```yaml
acceptance-source: tests/ownership_spec.rs
```

Map each scenario to its executable test in the main plan.

| Scenario | Test |
| --- | --- |
| Establish owner rejects second owner | `entity::entity::establish_owner_rejects_second_owner` |

For Rust, declare host modules using ordinary `mod` declarations.
For TypeScript, use explicit relative source imports and a string test name.
Map that name with spaces replaced by underscores.

## Install the Rust parser

Use Python 3.11 or later for Rust checks. The generated workflow uses Python 3.12.
From the repository root, create a virtual environment and install the Tree-sitter bindings and Rust grammar.

```bash
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install tree-sitter==0.27.0 tree-sitter-rust==0.24.2
python3 -B .workbenches/scenario_gate.py
```

Activate the environment before each Git commit. The hook uses the first `python3` on the search path.
For a graphical Git client, start the client from the active environment.
The checker loads the parser only for Rust. It never installs packages or runs submitted source.
Run the installer again to update an unchanged generated workflow.
If the workflow has local changes, add the Python setup and package installation steps before the scenario check.

## Install the TypeScript compiler

Install Node.js and the TypeScript compiler with the JavaScript parsing interface before checking TypeScript sources.

```bash
npm install --save-dev typescript@^6
```

The TypeScript 6 compiler exposes this parsing interface. The TypeScript 7 native compiler has a different interface.
The checker uses the installed compiler. It does not download dependencies or execute submitted test code.
Include the step definitions and protocol driver declarations in the selected sources.
Use only a supported source structure. The check fails if it cannot resolve evidence.

## Commands

Run from the repository root. Check a feature before locking its specification.

```bash
python3 -B .workbenches/<name>/checks/03-scenario-parity/check.py \
  .workbenches/<name>/stories/<xx-story>/features/<xx-feature>.md
```

The checker supports combined scenarios and executable mappings only for legacy features.
Accept legacy mappings only when `plans/technicals/<xx-feature>/` and its `core.md` are absent.
An older flat plan in `plans/` or `plans/technicals/<xx-feature>.md` does not affect this decision.
If the feature directory or `core.md` exists, require the `## Executable specification` section in `core.md`.
The check rejects executable evidence in both the feature and `core.md`. Keep all new executable evidence in `core.md`.
Story and workbench checks count each feature once. They skip model, database and platform plan files.

Check all features in a story.

```bash
python3 -B .workbenches/<name>/checks/03-scenario-parity/check.py \
  .workbenches/<name>/stories/<xx-story>
```

Check all features in the workbench.

```bash
python3 -B .workbenches/<name>/checks/03-scenario-parity/check.py \
  .workbenches/<name>
```

Run the applicable check before a commit and in continuous integration.
Keep the specification lock in force.

## Expected observation

- Exit code `0`.
- `checked <n> feature files; 0 problems`, with at least one feature file.

## Failure meaning

- Missing or ambiguous scenario or test. Match each agreed scenario to one executable scenario.
- Missing steps or wrong step order. Use the agreed step names in order.
- Raw operations, direct driver calls or assertions in a scenario. Move them into the appropriate named step.
- Missing step definitions, protocol actions or observation assertions. Supply the required source evidence.
- Empty input, unsupported syntax or unresolved source. Supply a supported executable specification and its source files.

The matcher compares name tokens after normalizing common words, case and suffixes.
A score below `0.7` fails.
The check reads source code without executing it.
Run the acceptance tests separately to verify the actual behavior.

## Evidence for the fresh agent

Return the command, exit code, full output, count of feature files and the checked boundary.


## Check the boundary between steps and drivers

The checker follows named steps and supported helper calls.
It checks for direct host operations in those bodies, including selector lookup, focus, reveal, scrolling, key dispatch, and raw measurements.
These operations belong in concrete protocol drivers.
Domain actions and typed application observations belong in the named steps.
The checker rejects known observation-only calls as the sole evidence of a When action.
An explicit reading action can supply action evidence when the step uses its result.
The checker also rejects direct comparisons of an expression with itself.

The checker reserves known host method names, including `key`, `tap`, `bounds`, `raw_bounds`, and `rawBounds`.
A domain method with one of these names can produce a false positive.
Use a more specific domain capability name. A typed observation field such as `bounds` remains valid.
The automated check does not prove the meaning of every domain method or the origin of every expected value.

A reviewer must trace each acceptance scenario through its named step, reachable helpers, protocol declaration, and concrete driver.
Verify that the driver performs the requested application action or collects the requested observation.
Verify that the step compares that observation with an expected result from the agreed requirements.
Check that the step and driver do not reproduce the production calculation to derive the expected result.
Run the executable tests separately and inspect their failure locations.
