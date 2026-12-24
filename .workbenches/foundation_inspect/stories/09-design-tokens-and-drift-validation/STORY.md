---
status: completed
completed: 2026-12-24
---

# Discover design records and validate token drift

## Context

- A **design system record** (`DESIGN.md`) is the normative contract containing a machine-readable frontmatter and eight narrative sections.
- The **design sidecar** (`design.json`) extends `DESIGN.md` with tonal ramps, shadow tokens, motion tokens, breakpoints, component snippets, and verbatim narrative.
- A **project boundary** is a directory holding `.git`, `package.json`, or `.impeccable` without a `DESIGN.md`, or the home directory or filesystem root.
- **Monorepo ownership** lets an ancestor monorepo root share its `DESIGN.md` across bounded packages when workspace patterns or `apps`/`packages` match without negation.
- **Sanctioned class selectors** are backticked class names in `DESIGN.md` not condemned by a heading chain or local clause.
- **Normative artifacts** (`PRODUCT.md`, `DESIGN.md`, and `design.json`) define system truth; **derived artifacts** (`tokens.css`, `tokens.json`, Tailwind themes, and theme files) are regenerated from them.
- **Scan mode** extracts reused tokens from existing code and rendered styles; **seed mode** creates a provisional `DESIGN.md` after `PRODUCT.md` exists.
- **Drift checks** (`design-system-font`, `design-system-font-size`, `design-system-color`, `design-system-radius`) verify code and rendered views against token allowlists and tolerances.
- **Cascading Style Sheets (CSS)** defines visual rules, custom properties, and computed styles.
- **HyperText Markup Language (HTML)** and **Scalable Vector Graphics (SVG)** provide static markup surfaces.
- **JavaScript Object Notation (JSON)** encodes the sidecar and exported token files.
- **Yet Another Markup Language (YAML)** subset encodes the `DESIGN.md` frontmatter.

## Rust runtime

The confirmed asynchronous Rust runtime is `Valtron`, confirmed by the owner on 23 December 2026.
Asynchronous Rust tests use `#[valtron::test]`.

## Goal

[Inspect the running interface](../../GOAL.md).

## Outcome

As an application author, I locate the governing `DESIGN.md` and `design.json` sidecar deterministically across project and monorepo boundaries.
I keep normative token definitions separate from generated code tokens and flag stale sidecars automatically.
I validate primary fonts, font sizes, palette and shadow colors, and border radii against exact tolerances across source scans and live browser runs.
I receive `not-applicable` when no design record or no allowlist exists, so missing records never count as passes.

## Example

I inspect a package inside a monorepo workspace that lacks its own `DESIGN.md`.
Upward discovery stops at the package boundary, verifies workspace ownership at the monorepo root, and loads the root `DESIGN.md` and sidecar.
The loader parses the YAML subset frontmatter, checks that the sidecar is not more than 1000 milliseconds older than `DESIGN.md`, and extracts sanctioned class selectors.

Next, I run the four design-system checks across source files and the live browser page.
On source files, `design-system-font-size` flags a `19px` literal outside the 0.5-pixel tolerance, while `var()` colors pass source scanning.
On the live browser page, computed values resolve `var()` tokens, catching an off-palette resolved color beyond 6.0 channel units.
I fix the defect in code or update `DESIGN.md` with owner approval, regenerate the sidecar and derived files, and confirm all checks pass.

## Activities and narratives

### Activity 1: Resolve `DESIGN.md` and the `design.json` sidecar across project boundaries

1. I resolve the starting directory from an existing or missing target path and walk upward checking `DESIGN.md`, `Design.md`, and `design.md` in root, `.agents/context`, and `docs`.
2. I stop upward traversal at project boundaries, home directories (including resolved real paths), and filesystem roots unless an owning monorepo root applies.
3. I evaluate monorepo workspace patterns from `.impeccable` project roots before package-manager files (`package.json`, `lerna.json`, `pnpm-workspace.yaml`) and the `apps` or `packages` fallback.
4. I resolve the sidecar from the first existing candidate path and report `not-applicable` when no `DESIGN.md` exists.

### Activity 2: Parse normative frontmatter, sidecar extensions, and sanctioned selectors

1. I parse the `DESIGN.md` YAML subset (nested mappings, scalars, escapes, and comments) and ignore unsupported sequence or block-scalar syntax.
2. I enforce normative precedence from `PRODUCT.md` through `DESIGN.md` and `design.json` down to derived files, marking the sidecar stale when `DESIGN.md` is over 1000 milliseconds newer.
3. I extract up to 64 unique backticked class selectors from `DESIGN.md` while dropping any selector condemned by negative headings or local clauses.

### Activity 3: Build token allowlists and detect drift across source and browser surfaces

1. I build exact primary-font allowlists from `typography.*.fontFamily`, dropping the 17 generic font families.
2. I build a 16-pixel-root literal font-size ramp (`px` and `rem`) for source-scan checks, evaluating `clamp()` endpoints within 0.5 pixels.
3. I parse supported color syntaxes into Standard Red Green Blue (sRGB) channels and enforce a 6.0-channel tolerance, plus 0.02 alpha tolerance for sidecar shadow colors.
4. I build radius allowlists from `rounded` and `roundedMeta` within 0.5 pixels and permit radii of 99 pixels or more when a pill radius is declared.

### Activity 4: Establish new or updated records through scan or seed mode and close the drift loop

1. I confirm `PRODUCT.md` exists before establishing a visual system, choosing scan mode for existing code or seed mode before implementation.
2. I compare source-scan results against browser results to catch `var()` blind spots and resolve each drift finding cleanly.

## Features

- [Design record discovery and sidecar parsing](features/01-design-record-discovery-and-sidecar.md)
- [Token allowlists and drift validation](features/02-token-allowlists-and-drift-checks.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Research approval | during-writing | Confirm owner approval for every research note before planning. |
| 02 | Documentation and style check | during-writing | Verify links, domain language, and Simplified Technical English (STE). |
| 03 | Scenario parity | after-feature | Verify every scenario maps to one named host test on each platform. |
| 04 | Specification lock | after-feature | Freeze confirmed features, plans, and executable specifications together. |
| 05 | Design record and drift validation | after-story | Prove discovery, monorepo inheritance, YAML/sidecar parsing, and all four token checks. |
