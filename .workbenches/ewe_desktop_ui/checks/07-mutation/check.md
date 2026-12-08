---
id: mutation
trigger: after-feature
order: 07
scope: the production operations of one feature
severity: high
---

# Check 07: The specification kills every mutation

## Purpose

Prove that the locked executable specification detects a change in every
production operation of the feature.

The agent lists every operation, guard, error path, state update, default, and
result mapping that the feature owns. It changes one at a time and runs the
locked executable specification. A change that the tests detect is killed. A
change that leaves every test passing survived. A survivor means the
specification does not prove that behaviour.

## Falsifies

The claim that the executable specification proves the behaviour of every
production operation in the feature.

## Prerequisites

- The feature has its production implementation.
- The feature has a locked executable specification. See the spec-lock check.
- The worktree is clean.
- The language test command is known.

## Method

1. Read the feature document and the production code. List every operation that
   the feature owns:
   - each service trait method;
   - each branch, guard, and error path;
   - each state update, and its order;
   - each default, constant, configured limit, and boundary;
   - each result mapping: allowed or denied, signed in or refused, active or
     suspended.
2. For each operation, design at least one minimal mutation that must change
   observable behaviour:
   - invert a boolean or a guard;
   - change a comparison, such as `<` to `<=`;
   - return the other result or the other error variant;
   - remove, duplicate, or reorder a state update;
   - change a default or a constant;
   - skip a call or return early.
3. Apply one mutation. Run the locked executable specification. Record the
   result:
   - **killed**: at least one test fails. Name the test.
   - **survived**: every test passes. This is a failure of the check.
4. Restore the file before the next mutation. Never commit a mutation.
5. A survivor is a failure. Report the operation, the mutation, the test
   command, and the passing tests to the owner. The specification does not
   detect that change. The owner decides whether to revise the specification.
   Do not change the locked specification yourself.
6. Write the report. One line for each mutation:
   ```text
   killed: <operation> | <mutation>
   survived: <operation> | <mutation>
   ```
7. After the last mutation, prove that the worktree is clean, the lock still
   passes, and the report has no survivor:
   ```bash
   python3 checks/07-mutation/check.py verify <repo> \
     .workbenches/ewe_desktop_ui/spec-lock.json \
     checks/06-spec-lock/check.py \
     --report .workbenches/ewe_desktop_ui/checks/07-mutation/report.md
   ```

Do not mutate the test code. Do not combine two mutations.
Use the feature's production diff and public interface as the seed list.

## Tooling

If the language has an automated mutation tool, run it first:

```bash
cargo mutants --in-place -p <crate> --test <feature>_spec
```

Review every survivor by hand. The manual method is still required: the tool
proposes mutations, the agent proves that the specification kills them.

## Commands

```bash
<test command for the feature specification>
python3 checks/07-mutation/check.py verify <repo> \
  .workbenches/ewe_desktop_ui/spec-lock.json \
  checks/06-spec-lock/check.py \
  --report .workbenches/ewe_desktop_ui/checks/07-mutation/report.md
```

## Expected observation

- Every listed operation has at least one killed mutation.
- 0 survivors.
- `mutation worktree clean; specification locked; report has no survivors`
- exit code `0`

## Failure meaning

- `no mutation report`: write the report in the form above.
- `the report has no killed mutation`: run at least one mutation.
- `survived: <operation> | <mutation>`: the specification does not prove that
  behaviour. Report it to the owner. Do not edit the locked specification.
- `worktree not clean`: a mutation is still in the tree. Restore it with
  `git restore <file>`. A mutation must never reach a commit.
- A spec-lock failure: the mutation check or the implementation changed a
  locked file. Restore the file and report the change.

## Evidence for the fresh agent

Return a table with one row per mutation:

| Operation | Mutation | Test command | Result | Failing test |
| --- | --- | --- | --- | --- |

Return the report path, the list of operations, the count of killed and
survived mutations, the `verify` output, and its exit code.
