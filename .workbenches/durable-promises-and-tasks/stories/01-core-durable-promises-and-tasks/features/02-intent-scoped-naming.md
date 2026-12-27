# Feature: Intent-scoped naming and lineage

## Context

Every durable promise has a singular, human-readable unique name that encodes its root scope and nesting lineage.
A root promise uses `{root_name}`, which never contains a dot (`.`).
A direct child under a root uses `{root_name}.{child_name}`, where the first dot separates the root from the child path.
Nested sub-children under a child use `{root_name}.{child_name}::{sub_childname}` and extend further with `::` for each deeper level.
A linked task uses `task::{promise_name}`, keeping the exact same promise name after the `task::` prefix.

Every segment (`root_name`, `child_name`, `sub_childname`) is nonempty and forbids `.`, `::`, whitespace, and a leading `task::` prefix.
Callers derive stable segment keys from domain intent (such as customer and transaction identifiers or map keys), never from positional call counters or list indexes.
Because names follow intent rather than call position, relocating or reordering named calls inside a function preserves every promise name and deterministic identifier (ID).

Configurable bounds protect indexes and prevent runaway nesting: `max_name_bytes` (default 1,024 bytes), `max_segment_bytes` (default 128 bytes), and `max_nesting_depth` (default 32 levels).
Any name, segment, or derived intent key that exceeds its configured bound fails with an error and is never silently truncated.

## Scenarios

```gherkin
Feature: Intent-scoped naming and lineage

  Rule: Valid promise names follow the root, direct-child, and nested sub-child grammar

    Scenario: Valid root promise name parses with depth zero and no parent
      Given the naming validator is configured with default bounds
      When a caller validates a nonempty root name containing no dot, double colon, whitespace, or leading task prefix
      Then validation succeeds with depth zero, root equal to the full name, and no parent name
      And the linked task name equals task:: followed by the root name

    Scenario: Valid direct child name parses with depth one and root as parent
      Given a valid root name and a valid child segment
      When a caller builds or parses the direct child name joined by a single dot
      Then validation succeeds with depth one, root equal to the root name, and parent name equal to the root name

    Scenario: Valid nested sub-child name parses with exact depth and immediate parent
      Given a valid direct child name and two nested sub-child segments joined by double colons
      When a caller builds or parses the nested sub-child name
      Then validation succeeds with depth three, root equal to the root name, and parent name equal to the immediately enclosing child path

    Scenario: Relocating named child calls preserves identical unique names and deterministic IDs
      Given a workflow with two named child steps under the same root
      When the workflow reorders the two child calls without changing their intent keys
      Then each step builds the exact same unique name and deterministic promise ID as before reordering

  Rule: Segments forbid empty values, reserved separators, whitespace, and leading task prefixes

    Scenario: Root name containing a dot fails validation
      Given the naming validator is configured with default bounds
      When a caller attempts to validate a root name containing a dot
      Then validation fails as an invalid root name

    Scenario: Segment containing reserved separators or whitespace fails validation
      Given a valid root name
      When a caller attempts to build a child or sub-child segment containing a dot, double colon, whitespace, or empty text
      Then validation fails as an invalid segment

    Scenario: Promise name starting with the reserved task prefix fails validation
      Given the naming validator is configured with default bounds
      When a caller attempts to validate a promise name starting with task::
      Then validation fails because task:: is reserved for task names

    Scenario: Malformed raw promise name with trailing or repeated separators fails parsing
      Given the naming validator is configured with default bounds
      When a caller parses a raw name with a trailing dot, trailing double colon, empty child segment, or a second dot inside the child path
      Then parsing fails as an invalid promise name

  Rule: Configurable length and depth bounds always fail with an error and never truncate

    Scenario: Segment exceeding max_segment_bytes fails without truncating
      Given a configured max_segment_bytes limit
      When a caller validates or derives a segment longer than max_segment_bytes
      Then validation fails with a segment-length error
      And no truncated segment is produced

    Scenario: Full promise name exceeding max_name_bytes fails without truncating
      Given a configured max_name_bytes limit
      When a caller builds a nested promise name whose total byte length exceeds max_name_bytes
      Then building fails with a name-length error
      And no truncated name is produced

    Scenario: Nesting depth exceeding max_nesting_depth fails
      Given a configured max_nesting_depth limit
      When a caller nests a sub-child deeper than max_nesting_depth
      Then building fails with a nesting-depth error

  Rule: Derived intent keys enforce length and character validation automatically

    Scenario: Valid intent key derives a deterministic segment
      Given an input carrying stable domain identity
      When the caller derives its validated intent key within max_segment_bytes
      Then the derived key is deterministic across repeated calls and valid as a name segment

    Scenario: Over-length or invalid intent key fails automatically without truncating
      Given an input whose raw key exceeds max_segment_bytes or contains forbidden characters
      When the caller invokes the validated intent key derivation
      Then derivation fails with a typed validation error and never returns a truncated key

  Rule: Store creation enforces parsed name lineage against root_scope and parent

    Scenario: Creating a root promise with a child-shaped unique name fails
      Given the durable store is ready
      When a requester calls Create promise or Create task with no parent but a child-shaped unique name containing a dot
      Then the store rejects the request as invalid lineage

    Scenario: Creating a child promise whose parsed parent disagrees with the supplied parent fails
      Given a locked parent task under Root R
      When the owning worker creates a child under Parent P with a unique name whose parsed parent does not equal Parent P's unique name
      Then the store rejects the request as invalid lineage

    Scenario: Creating a child promise whose parsed root disagrees with root_scope fails
      Given a locked parent task under Root R
      When the owning worker creates a child whose unique name starts with a different root than root_scope
      Then the store rejects the request as invalid lineage

    Scenario: Creating a detached branch under the root keeps nesting depth flat at one
      Given a locked nested sub-child task under Root R
      When the owning worker creates a detached child directly under Root R using a unique branch segment
      Then the detached child has depth one under Root R and does not grow the nested sub-child path
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Validate root name | Entity | Caller supplies or derives a root promise name. | Verifies nonempty, `<= max_segment_bytes`, `<= max_name_bytes`, and no `.`, `::`, whitespace, or leading `task::`. |
| Append child segment | Entity | Caller builds a direct child or nested sub-child from a validated parent name and segment. | Joins with `.` at depth 0 or `::` at depth >= 1; validates segment rules, `max_segment_bytes`, `max_name_bytes`, and `max_nesting_depth`. |
| Parse promise name | Entity | Store or caller inspects a raw promise name string. | Extracts `root_name`, `segments`, `depth`, `parent_name`, and `task_name`, or fails on any grammar or bound violation. |
| Derive intent key | Entity | Caller derives a stable segment key from a domain input. | Calls the input's raw key source and automatically enforces nonempty, forbidden-character, and `max_segment_bytes` checks without truncating. |
| Enforce lineage on create | Behaviour | Store handles `Create promise` or `Create task`. | Parses `unique_name` and confirms its `root_name` matches `root_scope` and its `parent_name` matches the supplied `parent` (or `None` for roots). |

## Scope

This feature owns the promise and task naming grammar, parser, child-name builder, validated intent-key derivation, configurable name/segment/depth limits, and lineage consistency checks during `Create promise` and `Create task`.
Client handles, proc macros (`#[valtron::durable_task]`), and `TaskContext` helpers belong to later stories (Stories 4–6).

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Validated promise name | Canonical nonempty string matching `{root_name}` or `{root_name}.{c0}(::{c_i})*`; exposes `root_name`, `parent_name`, `depth`, and `task_name` (`task::{promise_name}`). | Naming module |
| Validated segment | Nonempty string (`<= max_segment_bytes`) containing no `.`, `::`, whitespace, or leading `task::`. | Naming module |
| Naming bounds | Configurable `max_name_bytes` (default 1,024), `max_segment_bytes` (default 128), and `max_nesting_depth` (default 32) on `PromiseConfig`. | Host configuration |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Every segment is nonempty, `<= max_segment_bytes`, and contains no `.`, `::`, whitespace, or leading `task::` prefix. |
| L2 | Bound | Every promise name has byte length `<= max_name_bytes` and nesting depth `<= max_nesting_depth`; violations always return an error and never truncate. |
| L3 | Inverse | Formatting a validated promise name and parsing it back produces the exact same `root_name`, `parent_name`, segments, and `depth`. |
| L4 | Linkage | The linked task name is always `task::{promise_name}`; `task::` is forbidden as a promise root prefix. |
| L5 | Idempotence | Deriving an intent key from the same domain input always produces the exact same validated segment, independent of call position. |
| L6 | Ordering | Validated intent-key derivation always enforces segment character and length checks before returning a key. |
| L7 | Linkage | On `Create promise` and `Create task`, parsed `root_name` always equals `root_scope`, and parsed `parent_name` always equals the parent promise's `unique_name` (or `None` for a root). |
| L8 | Atomicity | A rejected name or lineage check stores no promise or task and leaves parent state unchanged. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | No valid `root_name` contains a dot (`.`). |
| I2 | Every valid promise name has at most one dot (`.`), separating `root_name` from its `::`-delimited child path. |
| I3 | No valid promise name or derived intent key is ever silently truncated to fit a bound. |
| I4 | Every stored promise's `unique_name` parses cleanly and agrees with its `root_scope`, `root`, and `parent` fields. |
| I5 | Every linked task name equals `task::{promise.unique_name}`. |
| I6 | Reordering named child calls inside a workflow never changes their validated promise names or deterministic IDs. |
