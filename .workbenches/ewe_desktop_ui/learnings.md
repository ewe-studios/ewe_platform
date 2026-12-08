# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| 01 | Scenario parity accepted Python in a Rust workbench | Specification checks | 2026-12-08 |
| 02 | Fixed acceptance paths became stale | Specification checks | 2026-12-08 |
| 03 | Story structure and executable evidence need separate checks | Story review | 2026-12-08 |
| 04 | Desktop example evidence has limits | GPUI research | 2026-12-08 |
| 05 | Acceptance driver research precedes implementation | Task 02 | 2026-12-08 |

## 01. Scenario parity accepted Python in a Rust workbench

The old parity check matched words in scenario and test names.
When it found no Rust test declarations, it accepted Python function names from the same document.
The check did not read the workbench stack or run the tests.
The embedded Python draft could pass without producing evidence that the desktop behavior worked.

The revised parity check requires Rust test results for the mapped scenarios.
A separate syntax review reads the declared stack and the actual code in documents and source.
This review also finds Python code with a Rust fence label or a Rust file extension.
The syntax gate detects changes to the scope or reviewed files by comparing content digests.


## 02. Fixed acceptance paths became stale

The previous checks named specific Rust files. Removing the checklist draft left those names without their files.
Feature metadata now identifies the Rust source, Cargo package, and integration test target.
Scenario parity checks the registration and runs the target.
A story without feature documents has no scenario parity result.

## 03. Story structure and executable evidence need separate checks

The story records describe the person's situation and the events in each example.
The feature records describe the same observable results with Gherkin scenarios.
The documentation check verifies links and code fences. A text review verifies where the examples and scenarios appear.

Scenario parity stops at missing acceptance registration for all three features.
The records still need Rust test mappings and results. The demonstrations still need observations from the rendering targets.

## 04. Desktop example evidence has limits

The standalone GPUI counter provides native window and input evidence on macOS.
The cookbook source shows how a root retains screens, how a view owns input, and how a parent receives a selection.
The cookbook launch provides no measured zoom result. These records provide no acceptance results for the Foundation stories.

The owner discussed the evidence and specified stable receiver names and explicit command targets.
The original discussion did not approve the recovered notes. The owner approved the five notes and three stories in a later message.
The approval check matches the owner message in the session archive. Executable acceptance evidence remains pending.

## 05. Acceptance driver research precedes implementation

The uncommitted acceptance driver draft is paused.
The [research task](tasks/02-research-rendering-and-input/task.md) tracks the source trace, existing tests, and raw host observations.
The coordinator will discuss this evidence and the open questions with the owner before choosing an acceptance driver.
