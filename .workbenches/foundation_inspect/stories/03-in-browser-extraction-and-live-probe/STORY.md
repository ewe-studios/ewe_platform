---
status: completed
completed: 2026-12-24
---

# Extract page snapshots and probe live browser interfaces

## Context

- A **built-ins stash** captures native browser constructors, namespaces, and window functions before page scripts overwrite globals.
- A **page snapshot** records elements, open shadow trees, computed styles, geometry, states, animations, and media in one pass.
- A **live probe** answers follow-up queries over live elements through an integer handle registry without in-page WebAssembly (WASM).
- A **visual-contrast pass** reads real pixels from images, canvases, backgrounds, and gradients behind text.
- A **presentation overlay** draws outlines, labels, a banner, and a spotlight over findings while staying invisible to rule measurements.
- An **offscreen session** runs rule checks in an isolated extension context over a bounded snapshot and staged messages.
- A **live variant loop** cycles generated interface variants before and after edits while preserving original snapshots for replay.
- **Content Security Policy (CSP)** restricts which scripts and WebAssembly modules a browser page may execute.
- **Document Object Model (DOM)** represents the live tree of elements and text nodes inside a browser document.
- **Cascading Style Sheets (CSS)** defines visual styles, layout properties, keyframes, and linked stylesheets for a page.
- **Cross-Origin Resource Sharing (CORS)** controls whether scripts can read pixels or rules from another origin.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I extract complete browser snapshots without bypassing Content Security Policy (CSP) or injecting WebAssembly (WASM).
I query live handles, readable stylesheets, and pixel contrast while refusing cross-origin frame reads with explicit `unknown` reasons.
I view optional in-page outlines and banners that never pollute measurements, and I compare live variants against preserved snapshots.

## Example

I inspect a web application that enforces a strict Content Security Policy (CSP) and overwrites the global `Map` constructor.
The built-ins stash protects native operations, and the passive producer serializes the Document Object Model (DOM) without WASM.
Because the page holds many elements, I raise the byte limit and inspect any truncation report cleanly.

Next, the evaluator asks follow-up hit-test, last-word, and linked stylesheet queries through the live probe until rules converge.
The visual-contrast pass reads pixel colors across gradient and image backgrounds and returns `unknown` for an unpermitted cross-origin frame.

When I run an in-page scan, the presentation overlay highlights failing elements with cycling labels and a hover spotlight.
Raw captures ignore overlay markup, and toggling the overlay off removes every marker cleanly.

Finally, an offscreen session runs the same scan over bounded messages, cleans up on disconnect, and drives live variants.
I compare variant two against the original view, confirm that the finding clears, and replay the original snapshot.

## Activities and narratives

### Activity 1: Extract CSP-safe page snapshots with a built-ins stash

1. I inject the built-ins stash before page scripts execute and protect native constructors, namespaces, and window functions.
2. I capture a page snapshot under strict CSP without enabling bypass flags or running WASM inside the page.
3. I record light elements, open shadow trees, interned styles, pseudo-elements, text geometry, states, animations, and media readiness.
4. I enforce configurable element and byte caps and report truncation cleanly without returning a false pass.

### Activity 2: Query live probes and measure visual contrast

1. I index captured elements in an integer handle registry and return explicit sentinel errors for invalid selectors.
2. I answer follow-up hit-test, linked stylesheet, and last-word queries until rule evaluation reaches a fixpoint.
3. I read image and canvas pixels across translucent stacks and gradients to verify text contrast.
4. I refuse cross-origin frame reads and unpermitted cross-origin assets explicitly with clear `unknown` reasons.

### Activity 3: Run in-page scans and isolate the presentation overlay

1. I invoke the in-page scan interface to collect structured element groups and page-level findings.
2. I display element outlines, cycling labels, a page banner, and a hover spotlight over fixed and modal layers.
3. I exclude every presentation overlay node from captured HyperText Markup Language (HTML) clones, snapshot trees, and rule measurements.
4. I toggle overlay visibility or remove the overlay and confirm that no artifacts or state remain.

### Activity 4: Drive offscreen sessions and compare live variants

1. I execute offscreen snapshot scans over bounded staged messages and sequential session queuing.
2. I cancel superseded or disconnected offscreen sessions immediately and free loaded snapshots and pending callbacks.
3. I cycle live interface variants within arrived bounds and restore or accept changes cleanly.
4. I compare before and after variant snapshots while keeping the original snapshot intact for replay.

## Features

- [Content Security Policy (CSP)-safe snapshot extraction](features/01-csp-safe-snapshot-extraction.md)
- [Live probe and visual contrast](features/02-live-probe-and-visual-contrast.md)
- [In-page scan and presentation overlay](features/03-in-page-scan-and-overlay.md)
- [Offscreen session and live variant loop](features/04-offscreen-session-and-live-variant-loop.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Scenario parity | after-feature | Verify every scenario maps to one named host test on each platform. |
| 04 | Specification lock | after-feature | Freeze confirmed features, plans, and executable specifications together. |
| 05 | Live browser extraction validation | after-story | Prove passive extraction, live probes, overlays, offscreen sessions, and variant replay end-to-end. |
