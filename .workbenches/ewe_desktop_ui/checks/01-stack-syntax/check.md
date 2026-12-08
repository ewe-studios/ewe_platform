---
id: stack-syntax
trigger: during-writing, before-spec-lock, before-handoff
order: 01
scope: specification documents, executable examples, and acceptance-test source
severity: high
---

# Check 01. Specification syntax matches the workbench stack

A fresh language model reviewer reads the syntax in the current scope.
The declared stack comes from the metadata at the top of [WORKBENCH.md](../../WORKBENCH.md).

## Run the review

1. Generate the snapshot from the repository root.

   ```sh
   .workbenches/ewe_desktop_ui/checks/01-stack-syntax/check.sh snapshot
   ```

2. Give the snapshot and these instructions to a fresh reviewer that did not write the files.
3. Save the reviewer’s response verbatim as a tab-separated report in the assigned worktree.
4. Run the gate before specification lock and handoff.

   ```sh
   .workbenches/ewe_desktop_ui/checks/01-stack-syntax/check.sh verify <review-file>
   ```

The snapshot contains the workbench, goal, and release documents, and all files under the stories directory.
It includes the desktop acceptance test in `backends/foundation_ui_native/tests/gpui_rendering.rs`.
It also includes added or changed native test files and changes to the native package manifest.
Added or changed files under `examples/ui_todo` remain in scope.
The example scope starts from the workbench setup commit, so existing browser and mobile helpers keep their original languages.
Pass any additional executable samples or test sources as repository-relative paths to both commands.
Pass the same extra paths when you lock those files.

## Instructions for the reviewer

- Read the stack and every current file listed in the snapshot.
- Inspect all fenced and indented code examples. Identify the actual language from its syntax, regardless of labels and extensions.
- Check standalone executable examples and test files against the declared stack.
- Fail for Python in a Rust workbench, including a Rust fence or a Rust source file that contains Python.
- Fail when a source file or executable example has invalid syntax or an unsupported language.
- Check the contents of shell blocks. A command such as `cargo test` is ordinary tool usage. A test body embedded in a shell command must still match the stack.
- Treat Gherkin scenarios, Mermaid diagrams, and configuration data as documentation or data. Fail if any of them contains an executable example in another language.
- If you cannot read a file or determine its syntax, report a failure. Do not guess.
- Inspect the final bytes listed in the snapshot. Repeat the review if any file or scope changes.

On the first line, put `REVIEWER`, a tab, and the review session or agent reference.
Copy the `STACK` line as the second line.
Copy each `FILE` line in order. Add a tab, `PASS` or `FAIL`, a tab, and a specific finding.
Name the code or describe the reason a file needs no language check.
For a failure, include the line number and observed syntax. Leave any `MISSING` line in the report.

## Result

Exit code zero means every current file has a passing finding for its current content.
The gate fails when the report is missing, incomplete, failed, or out of date.
A missing file stops verification until the scope and files are ready for review.
The file digests bind findings to content and scope.
The reviewer reference links to the review record. The script cannot authenticate the reviewer.
