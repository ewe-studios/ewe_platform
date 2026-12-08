# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| 01 | Scenario parity accepted Python in a Rust workbench | Specification checks | 2026-12-08 |
| 02 | Fixed acceptance paths became stale | Specification checks | 2026-12-08 |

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
