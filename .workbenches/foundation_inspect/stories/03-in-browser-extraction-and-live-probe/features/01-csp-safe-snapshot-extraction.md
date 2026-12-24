# Feature: Content Security Policy (CSP)-safe snapshot extraction

## Context

**Content Security Policy (CSP)** restricts script execution and blocks WebAssembly (WASM) compilation inside strict browser pages.
A **built-ins stash** captures native browser constructors, namespaces, and window functions before page scripts overwrite shared globals.
A **page snapshot** is an immutable, single-pass serialized record of a live Document Object Model (DOM) document.
**Interned styles** store each unique computed style string once in a shared pool and index elements by integer position.
**Own-text geometry** records each element's direct non-blank text client rectangles without duplicating descendant subtree rectangles.
**Truncation** occurs when a document exceeds a configured element cap or serialized byte cap.
See [Story 03](../STORY.md).

## Domain models

- **Built-ins stash**: Keyed by `stash_id` for one initialized document. Freezes native constructors, bound namespaces, and window helpers before page scripts execute. Immutable once created.
- **Capture limits**: Keyed by `limits_id` per capture call. Sets explicit `max_elements` and `max_serialized_bytes` bounds plus shadow-root rules. Immutable during capture.
- **Page snapshot**: Identified by `snapshot_id`. Holds viewport metrics, document facts, an interned computed-style pool, ordered element records, and truncation status. Immutable once finalized.
- **Element record**: Identified by `(snapshot_id, element_index)`. Stores tag, namespace, parent link, open shadow host, slot, attributes, style index, bounds, direct text geometry, states, animations, and media readiness. Light elements precede open shadow elements.

See [Data models for Content Security Policy (CSP)-safe snapshot extraction](../plans/data-models/01-csp-safe-snapshot-extraction.md).

## Scenarios

```gherkin
Feature: Content Security Policy (CSP)-safe snapshot extraction

  Rule: Passive extraction captures a page snapshot without in-page WebAssembly or Content Security Policy bypass

    Scenario: Extract a page snapshot under a strict Content Security Policy
      Given a live page enforces a Content Security Policy that blocks WebAssembly compilation
      When I run passive snapshot extraction on that page without bypassing page policy
      Then the extractor serializes a complete page snapshot using plain script execution
      And no WebAssembly module compiles inside the page and the policy remains unchanged

  Rule: A built-ins stash preserves native browser operations when page scripts overwrite globals

    Scenario: Protect capture logic after page scripts replace shared globals
      Given the built-ins stash captures native constructors, namespaces, and window functions before page scripts run
      And a page script later overwrites global collection, array, and serialization bindings
      When I run snapshot extraction on the modified page
      Then extraction uses the stashed native operations without type errors
      And the stash preserves callable constructors and bound static helpers

  Rule: Single-pass capture records light elements, open shadow trees, interned styles, geometry, states, animations, and media

    Scenario: Capture light elements, open shadow trees, styles, and pseudo-elements in order
      Given a page contains light elements, an open shadow tree, slotted nodes, and pseudo-elements
      And the page also contains a closed shadow root
      When I capture a page snapshot in a single pass
      Then the snapshot assigns light element identities before open shadow tree elements
      And the snapshot records interned computed styles, active pseudo-element properties, and placeholder colors
      And the closed shadow root stays omitted without guessing hidden elements

    Scenario: Capture text geometry, state pseudo-classes, running animations, and media readiness
      Given a page contains prose blocks, interactive state pseudo-classes, running animations, and image or video elements
      When I capture a page snapshot
      Then each element stores only its own direct text rectangles and last-word rectangles on prose blocks
      And the snapshot records active state pseudo-classes, animated property lists, and media readiness fields

  Rule: Configurable element and byte caps report truncation cleanly without returning false passes

    Scenario: Stop light-document capture when the element cap is exceeded
      Given a live page contains more light elements than the configured element cap
      When I capture a page snapshot with that explicit element cap
      Then capture stops at the cap and returns a clear element-cap error
      And the evaluator never treats the truncated result as a passing inspection

    Scenario: Drop over-budget open shadow trees whole while keeping the light document intact
      Given a page fits its light elements under the element cap
      And an open shadow tree pushes the total element count past the cap
      When I capture a page snapshot
      Then capture drops that shadow tree and later shadow trees whole
      And the light-document elements remain intact and indexed without shifting identities

    Scenario: Report an explicit error when serialized output exceeds the byte cap
      Given a captured page serializes to more bytes than the configured byte cap
      When snapshot serialization checks the configured byte cap
      Then capture returns a byte-limit truncation error with measured and limit sizes
      And no oversized partial snapshot reaches rule evaluation as complete data
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Stash built-ins | Behaviour | A new document initializes before page scripts run. | Freezes native constructors, namespaces, and bound window functions for later capture steps. |
| Capture page snapshot | Behaviour | A caller invokes passive extraction with explicit element and byte caps. | Walks the DOM once, interns styles, collects geometry and media, and serializes JavaScript Object Notation (JSON). |
| Enforce capture caps | Behaviour | Element counts or serialized bytes exceed configured limits. | Drops over-budget shadow trees whole or returns a typed truncation error without false passes. |

## Scope

This feature owns passive Content Security Policy (CSP)-safe DOM serialization, the built-ins stash, style interning, geometry capture, and cap enforcement.
It relies on a live browser page context with read access to computed styles and client rectangles.
It excludes follow-up hit-test queries, pixel contrast sampling, visual overlays, and cross-origin frame access.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Built-ins stash | Frozen record of native constructors, callable facades, bound namespaces, and window helpers. | Stash prelude |
| Page snapshot | Serialized document record containing viewport, document facts, interned string pool, and ordered element records. | Snapshot extractor |
| Element record | Stores tag, namespace, parent, shadow host, slots, attributes, interned styles, bounds, own-text rectangles, states, animations, and media. | Snapshot extractor |
| Capture limits | Configurable maximum element count and maximum serialized byte count with explicit defaults. | Capture caller |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Passive extraction captures a page snapshot without in-page WebAssembly or Content Security Policy bypass. |
| L2 | Freeze | A built-ins stash preserves native browser operations when page scripts overwrite globals. |
| L3 | Conservation | Single-pass capture records light elements, open shadow trees, interned styles, geometry, states, animations, and media. |
| L4 | Bound | Configurable element and byte caps report truncation cleanly without returning false passes. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Passive snapshot extraction never invokes Content Security Policy (CSP) bypass APIs or compiles WebAssembly inside the page. |
| I2 | Adding open shadow trees never shifts the numeric identity of any light-document element. |
| I3 | Each element records only its own direct text rectangles rather than duplicating descendant lines. |
| I4 | Exceeding an element cap or byte cap never returns a silent pass or partial unflagged snapshot. |
