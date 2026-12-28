# Feature: Intent-scoped naming and lineage

## Context

Every durable promise has a singular, human-readable unique name that encodes its root scope and nesting lineage.
A root promise uses `{root_name}`, which never contains a dot (`.`).
A direct child under a root uses `{root_name}.{child_name}`, where the first dot separates the root from the child path.
Nested sub-children under a child use `{root_name}.{child_name}::{sub_childname}` and extend further with `::` for each deeper level.
Nesting depth equals the count of child segments: a root has depth 0, `{root_name}.{child_name}` has depth 1, and `{root_name}.{child_name}::{sub_childname}` has depth 2.
A linked task uses `task::{promise_name}`, keeping the exact same promise name after the 6-byte `task::` prefix.

The parser checks for a leading `task::` prefix (case-insensitive) on the full promise name first and rejects it with a dedicated `ReservedTaskPrefix` error.
Every segment (`root_name`, `child_name`, `sub_childname`) is nonempty and forbids `.`, any colon (`:`), whitespace, and Unicode control or format characters.
A bare segment named `task` is valid because it contains no colon, and its linked task name is `task::task` or `task::{root_name}.task`.
Every promise name, segment, `root_scope`, and `get_by_name` lookup normalizes to lowercase before length validation, hashing, and exact 8-bit Unicode Transformation Format (UTF-8) byte comparison, so `Order-1` and `order-1` always map to the same canonical `order-1` promise and `PromiseId`.

Callers build each segment in one of two ways:
1. A direct user-defined segment name (such as `order-42`).
2. A **label** (user-defined name or an action's static name, such as `charge_card`) joined with `-` to a **compact ID** (`{label}-{compact_id}`).

The compact ID comes either from a supplied Universally Unique Identifier (UUID) or from a context value that implements the intent-key hashing trait.
A compact-ID helper hashes arbitrary content bytes with BLAKE3 and encodes the digest in lowercase Base32 (no padding, alphabet `a-z`, `2-7`), which is 100% URL-safe and immune to case-folding collisions.
The default compact ID uses 128 bits (26 lowercase characters), giving UUID-grade collision avoidance in 10 fewer bytes than a 36-character UUID string.
Callers can also request a custom compact-ID length within 1 to 128 bytes when needed.
Joining `{label}` and `{compact_id}` with `-` validates both parts and checks the combined segment against `NameLimits::max_segment_bytes`, returning an error instead of truncating.
Because names follow intent rather than call position, relocating or reordering named calls inside a function preserves every promise name and deterministic identifier (ID).

Each `PromiseStore` backend defines and returns its own `NameLimits` value struct (`max_name_bytes`, `max_segment_bytes`, `max_nesting_depth`) by value via `store.name_limits()`.
The store exposes no setter to change its limits, so callers can inspect backend bounds without changing them.
`MemoryPromiseStore` defines `max_name_bytes = 1,024`, `max_segment_bytes = 128`, and `max_nesting_depth = 32`.
`max_name_bytes` bounds `promise_name` alone, so the derived `task_name` allows up to `max_name_bytes + 6` bytes.
`NameLimits` validates `max_segment_bytes >= 1` and `max_name_bytes >= max_segment_bytes` at construction and rejects invalid bounds with a typed error.
Any name, segment, or derived intent key that exceeds a backend bound fails with a typed error and never truncates.
Reading an already-stored promise (`get_by_name`, `get_by_id`) succeeds even if a backend later tightens its `NameLimits`.

On `Create promise` and `Create task`, the store validates in this exact 5-step order:
1. Verify the actor signature.
2. Parse `unique_name` and check syntax and the backend's `NameLimits`.
3. Verify lineage consistency (`parsed.root_name == root_scope`, supplied `parent` exists, and `parsed.parent_name` matches `parent.unique_name` or `None` for a root).
4. Run idempotent lookup on `unique_name` (and check parameters and `data_hash`); if a matching record already exists, return it unchanged marked as `Existing`.
5. Verify the owning task lock (for children), check deadline, and persist the new record marked as `Created`.

A worker locks a task, never an unrelated ancestor.
A worker locked on `R.c1::c2` spawns children (normal or detached) under `parent = R.c1::c2` (such as `R.c1::c2::branch`) and never claims `parent = R` without holding `R`'s lock.

## Scenarios

```gherkin
Feature: Intent-scoped naming and lineage

  Rule: Valid promise names follow the root, direct-child, and nested sub-child grammar

    Scenario: Valid root promise name parses with depth zero and no parent
      Given a backend with default NameLimits
      When a caller validates a nonempty root name with no dot, colon, whitespace, or control characters
      Then validation succeeds with depth zero, root equal to the full name, and no parent name
      And the linked task name equals task:: followed by the root name

    Scenario: Bare segment named task is valid as a root name
      Given a backend with default NameLimits
      When a caller validates the root name task
      Then validation succeeds with depth zero and root equal to task
      And the derived task name equals task::task

    Scenario: Bare segment named task is valid as a child segment under another root
      Given a backend with default NameLimits and a separate root named order
      When a caller validates the direct child name order.task
      Then validation succeeds with depth one, root equal to order, and parent equal to order
      And the derived task name equals task::order.task

    Scenario: Valid direct child name parses with depth one and root as parent
      Given a valid root name and a valid child segment
      When a caller builds or parses the direct child name joined by a single dot
      Then validation succeeds with depth one, root equal to the root name, and parent name equal to the root name

    Scenario: Valid nested sub-child name parses with exact child-segment depth and immediate parent
      Given a valid direct child name and two nested sub-child segments joined by double colons
      When a caller builds or parses the nested sub-child name
      Then validation succeeds with depth three, root equal to the root name, and parent name equal to the immediately enclosing child path

    Scenario: Formatting and re-parsing a validated promise name preserves every field and deterministic ID
      Given a validated nested promise name
      When a caller formats the name as UTF-8 text and parses it back
      Then parsing produces the identical root, parent, segments, depth, PromiseId, and TaskId

    Scenario: Name matching normalizes to lowercase so mixed casing resolves to the same promise
      Given a stored promise created with unique name Order-1
      When a caller looks up order-1 or replays create with ORDER-1
      Then the store normalizes both to order-1 and returns the exact same promise and PromiseId

    Scenario: Relocating named child calls preserves identical unique names and deterministic IDs
      Given a workflow with two named child steps under the same root
      When the workflow reorders the two child calls without changing their intent keys
      Then each step builds the exact same unique name and deterministic PromiseId as before reordering

  Rule: Segments forbid empty values, dots, colons, whitespace, control characters, and leading task prefixes

    Scenario: Promise name starting with reserved task:: fails with ReservedTaskPrefix before segment checks
      Given a backend with default NameLimits
      When a caller attempts to validate a promise name starting with task::
      Then validation fails with ReservedTaskPrefix

    Scenario: Root name containing a dot fails validation
      Given a backend with default NameLimits
      When a caller attempts to validate a root name containing a dot
      Then validation fails as an invalid root name

    Scenario: Segment containing a single colon, double colon, dot, whitespace, control character, or empty text fails
      Given a valid root name
      When a caller attempts to build a child or sub-child segment containing any colon, dot, whitespace, control or format character, or empty text
      Then validation fails as an invalid segment

    Scenario: Malformed raw promise names fail parsing
      Given a backend with default NameLimits
      When a caller parses an empty string, leading or trailing dot, leading or trailing double colon, single colon, triple colon, second dot in the child path, whitespace, or control character
      Then parsing fails as an invalid promise name

  Rule: Backend NameLimits validate at construction and enforce bounds without truncation

    Scenario: NameLimits rejects zero max_segment_bytes or max_name_bytes smaller than max_segment_bytes
      Given invalid limit parameters with max_segment_bytes equal to zero or max_name_bytes less than max_segment_bytes
      When a backend constructs NameLimits
      Then construction fails with a typed invalid-limits error

    Scenario: Segment exceeding max_segment_bytes fails without truncating
      Given a backend NameLimits with a defined max_segment_bytes
      When a caller validates or derives a segment longer than max_segment_bytes
      Then validation fails with a segment-length error
      And no truncated segment is produced

    Scenario: Promise name at max_name_bytes succeeds with task_name at max_name_bytes plus six
      Given a backend NameLimits with a defined max_name_bytes
      When a caller builds a promise name whose UTF-8 byte length equals max_name_bytes
      Then validation succeeds
      And the derived task_name has byte length max_name_bytes plus six

    Scenario: Promise name exceeding max_name_bytes fails without truncating
      Given a backend NameLimits with a defined max_name_bytes
      When a caller builds a nested promise name whose UTF-8 byte length exceeds max_name_bytes
      Then building fails with a name-length error
      And no truncated name is produced

    Scenario: Nesting depth at max_nesting_depth succeeds and max_nesting_depth plus one fails
      Given a backend NameLimits with a defined max_nesting_depth
      When a caller nests a sub-child at depth equal to max_nesting_depth
      Then building succeeds
      When the caller nests one more sub-child at depth max_nesting_depth plus one
      Then building fails with a nesting-depth error

    Scenario: Reading an existing stored promise succeeds even after NameLimits are tightened
      Given a promise stored when the backend allowed longer names
      When the backend exposes tighter NameLimits on a later read
      Then get_by_name and get_by_id still return the existing stored promise

  Rule: Compact IDs and derived intent segments join label and deterministic identity without truncation

    Scenario: Compact ID helper hashes content into a 26-character 128-bit lowercase BLAKE3 Base32 ID
      Given arbitrary domain content bytes
      When a caller invokes the default compact-ID helper
      Then the helper returns a deterministic 26-character lowercase Base32 string using only a-z and 2-7 with no dots, colons, padding, or whitespace
      And distinct content bytes produce distinct compact IDs

    Scenario: Compact ID helper rejects requested lengths outside 1 to 128 bytes
      Given domain content bytes
      When a caller requests a compact-ID length of zero or greater than 128
      Then the helper rejects the request with a typed error

    Scenario: Joining an action or user label with a context value or UUID builds a validated segment
      Given a valid label such as charge_card and either a UUID or a context value implementing the intent-key trait
      When the caller builds the intent segment within max_segment_bytes
      Then the resulting segment equals label joined with hyphen and the deterministic compact ID
      And repeated calls with the same label and context produce the exact same segment

    Scenario: Over-length or invalid label or intent segment fails automatically without truncating
      Given a label or raw intent key whose combined segment exceeds max_segment_bytes or contains forbidden characters
      When the caller invokes the validated intent segment builder
      Then building fails with a typed validation error and never returns a truncated segment

  Rule: Store creation enforces the 5-step validation order, lineage consistency, and Created vs Existing outcomes

    Scenario: Creating a new promise or task returns Created and matching replay returns Existing unchanged
      Given the durable store is ready
      When a requester creates a valid root promise or task
      Then the store persists the record and returns it marked as Created
      When a requester replays the exact same create request with matching parameters and data_hash
      Then the store returns the existing record unchanged marked as Existing

    Scenario: Invalid signature fails before name syntax or lineage checks
      Given the durable store is ready
      When a requester submits a create request with an invalid signature and a malformed unique name
      Then the store rejects the request with a signature error first

    Scenario: Malformed or over-bound unique name fails before lineage or idempotent lookup
      Given the durable store is ready
      When a requester submits a signed create request with a malformed or over-bound unique name
      Then the store rejects the request with a naming error and writes nothing

    Scenario: Creating a root promise with a child-shaped unique name fails atomically
      Given the durable store is ready
      When a requester calls Create promise or Create task with no parent but a child-shaped unique name containing a dot
      Then the store rejects the request as invalid lineage and stores no promise or task

    Scenario: Creating a child promise with a missing parent fails as parent not found
      Given the durable store is ready
      When a worker creates a child referencing a parent PromiseId that does not exist
      Then the store rejects the request without writing any promise or task

    Scenario: Creating a child promise whose parsed parent disagrees with the supplied parent fails atomically
      Given a locked parent task under Root R
      When the owning worker creates a child under Parent P with a unique name whose parsed parent does not equal Parent P's unique name
      Then the store rejects the request as invalid lineage
      And Parent P stays locked with unchanged fence and no child is stored

    Scenario: Creating a child promise whose parsed root disagrees with root_scope fails atomically
      Given a locked parent task under Root R
      When the owning worker creates a child whose unique name starts with a different root than root_scope
      Then the store rejects the request as invalid lineage
      And Parent P stays locked with unchanged fence and no child is stored

    Scenario: A worker locked on a nested sub-child spawns a detached child under its own locked task
      Given Worker 2 holds the active lock on nested sub-child task R.c1::c2 under Root R
      When Worker 2 creates a detached child R.c1::c2::branch with parent equal to R.c1::c2 and detached set to true
      Then creation succeeds marked as Created with root equal to Root R, parent equal to R.c1::c2, and depth three
      And R.c1::c2 stays locked without blocking

    Scenario: A worker locked on a nested sub-child cannot spawn a child claiming parent R without holding R's lock
      Given Worker 2 holds the active lock on nested sub-child task R.c1::c2 while Root R is Blocked and retains Worker 1's active lease
      When Worker 2 attempts to create R.branch with parent equal to Root R
      Then the store rejects the request because Worker 2 does not hold the active lock on Root R
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Validate root name | Entity | Caller supplies or derives a root promise name. | Checks no leading `task::`, nonempty, `<= max_segment_bytes`, `<= max_name_bytes`, and no `.`, `:`, whitespace, or control/format characters. |
| Append child segment | Entity | Caller builds a direct child or nested sub-child from a validated parent name and segment. | Joins with `.` at depth 0 or `::` at depth >= 1; enforces segment rules, `max_segment_bytes`, `max_name_bytes`, and `max_nesting_depth`. |
| Parse promise name | Entity | Store or caller inspects a raw promise name string against a backend's `NameLimits`. | Checks leading `task::` first, then extracts `root_name`, `segments`, `depth`, `parent_name`, and `task_name`, or fails on any grammar or bound violation. |
| Derive compact ID | Entity | Caller passes arbitrary content bytes (or a context value) to the compact-ID helper. | Hashes bytes with BLAKE3 and encodes in lowercase Base32 without padding (default 128-bit / 26 chars; bounded in 1..=128). |
| Build intent segment | Entity | Caller supplies a user or static action label plus a UUID or context value implementing the intent-key trait. | Derives the deterministic compact ID, joins `{label}-{compact_id}`, and enforces segment characters and `max_segment_bytes` without truncating. |
| Enforce lineage on create | Behaviour | Store handles `Create promise` or `Create task`. | Executes the 5-step order: signature, name parse/limits, lineage match, idempotent lookup (`Existing`), lock/deadline/persist (`Created`). |

## Scope

This feature owns the promise and task naming grammar, parser, child-name builder, validated intent-key derivation, backend-owned `NameLimits`, `Created` vs `Existing` create outcomes, lineage consistency checks during `Create promise` and `Create task`, and a performance benchmark suite covering naming, hashing, and core store operations.
Client handles, proc macros (`#[valtron::durable_task]`), and `TaskContext` helpers belong to later stories (Stories 4–6).

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Validated promise name (`PromiseName`) | Canonical nonempty UTF-8 string matching `{root_name}` or `{root_name}.{c0}(::{c_i})*`; constructed only via validated builders/parsers (no unchecked constructors); exposes `root_name`, `parent_name`, `depth`, and `task_name` (`task::{promise_name}`). | Naming module |
| Validated segment (`NameSegment`) | Nonempty UTF-8 string (`<= max_segment_bytes`) containing no `.`, `:`, whitespace, or Unicode control/format characters; built directly or as `{label}-{compact_id}`. | Naming module |
| Compact ID (`CompactId`) | Deterministic BLAKE3 digest encoded in lowercase Base32 (`a-z`, `2-7`) without padding; default 128-bit (26 chars), bounded in 1..=128 chars; URL-safe and case-collision-free. | Naming module |
| Backend `NameLimits` | Validated value struct (`max_name_bytes`, `max_segment_bytes`, `max_nesting_depth`) with `max_segment_bytes >= 1` and `max_name_bytes >= max_segment_bytes`; returned by value from `store.name_limits()` with no store setter (`MemoryPromiseStore`: 1,024 / 128 / 32). | Each `PromiseStore` backend |
| Create outcome (`CreateOutcome` / `BoundCreateOutcome`) | Distinguishes `Created(Promise)` from `Existing(Promise)` and provides `handle()` (`PromiseHandle` with promise/task summary) and `into_future()` (resolving on settlement). | `PromiseStore` / `DurablePromises` |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Leading `task::` fails first with `ReservedTaskPrefix`; every segment is nonempty, `<= max_segment_bytes`, and contains no `.`, `:`, whitespace, or Unicode control/format characters. |
| L2 | Bound | Every promise name has UTF-8 byte length `<= max_name_bytes` (so `task_name <= max_name_bytes + 6`) and child-segment depth `<= max_nesting_depth`; violations always return an error and never truncate. |
| L3 | Inverse | Formatting a validated `PromiseName` and parsing it back produces the exact same `root_name`, `parent_name`, segments, `depth`, `PromiseId`, and `TaskId`. |
| L4 | Linkage | The linked task name is always `task::{promise_name}`; `task::` is forbidden as a promise prefix, while bare segment `"task"` is allowed. |
| L5 | Idempotence | Deriving a `CompactId` or `{label}-{compact_id}` segment from the same label and context or UUID always produces the exact same validated segment, independent of call position. |
| L6 | Ordering | Intent segment building always validates label characters, `CompactId` bounds (1..=128), and combined `max_segment_bytes` before returning a `NameSegment`, never truncating. |
| L7 | Ordering | `Create promise` and `Create task` always validate in order: (1) signature, (2) `unique_name` syntax and backend `NameLimits`, (3) lineage (`root_name == root_scope`, `parent` exists, `parent_name == parent.unique_name`), (4) idempotent lookup returning `Existing`, (5) task lock, deadline, and persist returning `Created`. |
| L8 | Atomicity | A rejected name, limit, lock, or lineage check stores no promise or task and leaves parent state and fence unchanged. |
| L9 | Read Compatibility | Reading an existing stored promise (`get_by_name`, `get_by_id`) succeeds even if a backend's `NameLimits` are later tightened. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | No valid `root_name` contains a dot (`.`) or colon (`:`). |
| I2 | Every valid `PromiseName` has at most one dot (`.`), separating `root_name` from its `::`-delimited child path, and is constructed only through validated paths. |
| I3 | No valid `PromiseName` or derived intent key is ever silently truncated to fit a bound. |
| I4 | Every stored promise's `unique_name` parses cleanly and agrees with its `root_scope`, `root: Option<PromiseId>`, and `parent: Option<PromiseId>` fields. |
| I5 | Every linked task name equals `task::{promise.unique_name}`. |
| I6 | Reordering named child calls inside a workflow never changes their validated `PromiseName` values or deterministic IDs. |
| I7 | Every backend `NameLimits` satisfies `max_segment_bytes >= 1` and `max_name_bytes >= max_segment_bytes`. |
