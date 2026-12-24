# Data models for Content Security Policy (CSP)-safe snapshot extraction

This document defines the domain data models for [Content Security Policy (CSP)-safe snapshot extraction](../../features/01-csp-safe-snapshot-extraction.md).
Owner approval is pending before technical exploration begins.
After owner approval, link this document from `plans/technicals/01-csp-safe-snapshot-extraction/core.md`.

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Built-ins stash | Freezes native browser operations before page scripts run | Stash prelude | L2 |
| Capture limits | Configures element count and serialized byte caps | Capture caller | L4, I4 |
| Page snapshot | Stores single-pass serialized document data and interned styles | Snapshot extractor | L1, L3, L4, I1, I2, I4 |
| Element record | Stores one captured element, its bounds, and direct text geometry | Snapshot extractor | L3, I2, I3 |

## Model definition for Built-ins stash

A built-ins stash uses a unique `stash_id` per initialized browser document.
It is created once before any page script executes, frozen immediately, and never modified or removed during page lifetime.
The stash prelude creates and freezes it; the snapshot extractor reads its native helpers to avoid overwritten globals.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| stash_id | Unique document stash identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| native_constructors | Frozen native browser constructors | Nonempty key-value map of callable constructors | Yes | None | Reject empty map or null |
| bound_namespaces | Frozen native namespace helper methods | Nonempty key-value map of bound functions | Yes | None | Reject empty map or null |
| bound_window_helpers | Frozen bound window methods | Nonempty key-value map of bound functions | Yes | None | Reject empty map or null |
| is_frozen | Whether stash entries resist page mutation | Boolean (always `true`) | Yes | None | Reject `false` |
| csp_bypass_used | Whether Content Security Policy (CSP) bypass ran | Boolean (always `false`) | Yes | None | Reject `true` |

All fields are mandatory on initialization with zero defaults and no null values.
Only the pre-script stash prelude writes this record once before freezing.

- **Valid example**: `stash_id = "stash-1"`, `is_frozen = true`, `csp_bypass_used = false`, with native collection, array, and JavaScript Object Notation (JSON) helpers bound.
- **Rejected example**: `stash_id = "stash-2"`, `is_frozen = false`, or `csp_bypass_used = true`. Stash initialization fails with unsafe-stash error, and capture aborts without bypassing CSP.

## Model definition for Capture limits

Capture limits use a unique `limits_id` per snapshot extraction invocation.
They remain immutable for the duration of that single-pass walk.
The capture caller supplies or defaults them when invoking capture; the snapshot extractor reads them to enforce caps.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| limits_id | Unique limit configuration identity | Nonempty string | Yes | None | Reject empty or null values |
| max_elements | Maximum captured elements allowed | Integer >= 1 | No | `10000` (configured default) | Reject zero, negative, or explicit null values |
| max_serialized_bytes | Maximum serialized JSON size in bytes | Integer >= 1 | No | `8388608` (configured default) | Reject zero, negative, or explicit null values |
| include_open_shadow_trees | Whether open shadow roots are walked | Boolean (`true` or `false`) | No | `true` | Reject explicit null values |
| omit_closed_shadow_roots | Whether closed shadow roots stay omitted | Boolean (always `true`) | No | `true` | Reject `false` or explicit null values |

Missing optional fields use their documented configuration defaults, while explicit null values fail validation before walking the Document Object Model (DOM).

- **Valid example**: `limits_id = "lim-1"`, `max_elements = 5000`, `max_serialized_bytes = 4194304`, `include_open_shadow_trees = true`, `omit_closed_shadow_roots = true`.
- **Rejected example**: `limits_id = "lim-2"`, `max_elements = 0`, `omit_closed_shadow_roots = false`. Capture fails immediately with invalid-limits error before touching the DOM.

## Model definition for Page snapshot

A page snapshot uses a unique `snapshot_id` per single-pass capture.
It is immutable once serialization completes or reports a cap error.
The snapshot extractor creates it in plain script without WebAssembly (WASM), and rule evaluation reads it.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Unique page snapshot identity | Nonempty string | Yes | None | Reject duplicates, empty, or null values |
| limits_id | Reference to active capture limits | Nonempty string matching a `CaptureLimits` | Yes | None | Reject unknown limits |
| viewport_width | Viewport width in pixels | Finite number > 0 | Yes | None | Reject zero, negative, or null values |
| viewport_height | Viewport height in pixels | Finite number > 0 | Yes | None | Reject zero, negative, or null values |
| device_pixel_ratio | Display pixel ratio | Finite number > 0 | Yes | None | Reject zero, negative, or null values |
| document_facts | Title, language, location, and CSP status | Nonempty structured record | Yes | None | Reject null or missing CSP compliance flag |
| interned_style_pool | Deduplicated computed style strings | Ordered list of unique strings | Yes | None | Reject explicit null or duplicate style entries |
| dropped_shadow_tree_count | Open shadow trees dropped for cap | Integer >= 0 | No | `0` | Reject negative or explicit null values |
| serialized_byte_count | Measured serialized JSON size in bytes | Integer >= 0 | Yes | None | Must trigger `truncated_byte_cap` if > `max_serialized_bytes` |
| status | Capture completion verdict | Choice of `complete`, `truncated_element_cap`, `truncated_byte_cap`, or `failed` | Yes | None | Never return `complete` when any cap was exceeded |
| error_detail | Explanation and sizes on truncation or failure | Nonempty string when `status` is not `complete`; null when `complete` | Conditional | `null` | Reject non-complete status without `error_detail` |

Units: `viewport_width` and `viewport_height` use CSS pixels; `serialized_byte_count` uses bytes.
If an open shadow tree pushes total elements above `max_elements`, capture drops that shadow tree and later shadow trees whole while keeping light elements intact.

- **Valid example**: `snapshot_id = "pg-1"`, `limits_id = "lim-1"`, `viewport_width = 1280`, `viewport_height = 800`, `device_pixel_ratio = 2.0`, `dropped_shadow_tree_count = 0`, `serialized_byte_count = 142000`, `status = "complete"`, `error_detail = null`.
- **Rejected example**: `serialized_byte_count = 5000000` with `max_serialized_bytes = 4194304` and `status = "complete"`. Validation rejects this as an invalid-truncation-status error so no oversized partial snapshot passes evaluation.

## Model definition for Element record

An element record uses the composite identity `(snapshot_id, element_index)` inside one page snapshot.
Light-document elements receive contiguous indices starting at `0` before any open shadow tree elements.
The snapshot extractor creates element records during the single pass, and rule evaluation reads them without modifying them.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| snapshot_id | Owning page snapshot identity | Nonempty string matching a `PageSnapshot` | Yes | None | Reject unknown snapshot |
| element_index | Capture-order integer identity | Integer >= 0, contiguous from `0` | Yes | None | Reject gaps, duplicates, or light-index shifts |
| tag_name | Element tag name | Nonempty string | Yes | None | Reject empty or null values |
| namespace | Element XML namespace | Nonempty string | Yes | None | Reject empty or null values |
| parent_index | Index of parent element | Integer >= 0 or null for root | No for root | `null` | Reject self-reference or unknown parent index |
| shadow_host_index | Host element index inside open shadow tree | Integer >= 0 or null in light tree | No | `null` | Reject negative or unknown host index |
| slot_name | Assigned slot name if slotted | Nonempty string or null | No | `null` | Reject empty non-null strings |
| attributes | Captured element attributes | Key-value string map | No | `{}` | Reject explicit null values |
| style_pool_index | Index into `interned_style_pool` | Integer >= 0 | Yes | None | Reject out-of-bounds index or null |
| pseudo_styles | Active pseudo-element styles and placeholder color | Key-value map of pool indices/colors or null | No | `null` | Reject invalid style pool indices |
| bounds | Layout rectangle (`x`, `y`, `width`, `height`) | Four finite numbers (`width >= 0`, `height >= 0`) | Yes | None | Reject negative dimensions or null |
| own_text_rects | Direct non-blank text client rectangles | List of rectangles (excludes descendant lines) | No | `[]` | Reject explicit null values |
| last_word_rects | Last-word rectangles on prose blocks | List of rectangles | No | `[]` | Reject explicit null values |
| active_states | Active state pseudo-classes | List of nonempty strings | No | `[]` | Reject explicit null values |
| animated_properties | Running animated property names | List of nonempty strings | No | `[]` | Reject explicit null values |
| media_readiness | Readiness fields for image or video elements | Structured readiness record or null | No | `null` | Reject invalid readiness states |

Units: all rectangles (`bounds`, `own_text_rects`, `last_word_rects`) use viewport CSS pixels.
Adding open shadow elements after light elements never shifts any light element's `element_index`.

- **Valid example**: `snapshot_id = "pg-1"`, `element_index = 4`, `tag_name = "p"`, `namespace = "http://www.w3.org/1999/xhtml"`, `parent_index = 1`, `shadow_host_index = null`, `style_pool_index = 2`, `own_text_rects` containing only direct lines of that `<p>`.
- **Rejected example**: `element_index = 4` duplicates a descendant element's `own_text_rects` or shifts `element_index` when an open shadow tree is added. Verification rejects the capture with geometry-duplication or identity-shift error.

## Relationships and model diagram

```mermaid
erDiagram
    BuiltinsStash ||--o{ PageSnapshot : protects
    CaptureLimits ||--o{ PageSnapshot : bounds
    PageSnapshot ||--o{ ElementRecord : contains
```

One frozen built-ins stash protects zero or more page snapshots captured in that document.
One capture limits record bounds one or more page snapshot captures.
Each page snapshot owns zero or more ordered element records; dropping a page snapshot removes all its element records together.

## State transitions

`Built-ins stash`, `Capture limits`, `Page snapshot`, and `Element record` are immutable once their single creation step completes.
They have no post-creation transitions.
When element count or serialized bytes exceed `Capture limits`, snapshot creation terminates in `truncated_element_cap` or `truncated_byte_cap` directly instead of mutating a completed snapshot.

## Compatibility requirements

Adding newly captured element fields (such as new media or animation attributes) must preserve contiguous light-first `element_index` ordering.
Changes to `interned_style_pool` indexing or own-text rectangle filtering require owner approval before updating downstream rules.
Default `max_elements` and `max_serialized_bytes` caps remain configurable per caller rather than fixed constants.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: Pending
- **Evidence**: Pending explicit owner approval before technical plan authoring
