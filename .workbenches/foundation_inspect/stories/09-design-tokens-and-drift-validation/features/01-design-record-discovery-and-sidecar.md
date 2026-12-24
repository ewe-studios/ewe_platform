# Feature: Design record discovery and sidecar parsing

## Context

A **design system record** (`DESIGN.md`) defines normative tokens in a frontmatter block and visual doctrine across eight ordered body sections.
**Upward discovery** walks from the resolved target directory toward ancestor directories to locate `DESIGN.md` without crossing unrelated project boundaries.
A **project boundary** is a directory containing `.git`, `package.json`, or `.impeccable` without a `DESIGN.md`, or a home directory or filesystem root.
**Monorepo ownership** permits an ancestor monorepo root to supply `DESIGN.md` across a bounded package when workspace patterns match and no negation overrides them.
The **design sidecar** (`design.json`) extends `DESIGN.md` with color metadata, tonal ramps, rounded metadata, shadows, motion, breakpoints, component snippets, and verbatim narrative.
**Normative precedence** separates upstream authority (`PRODUCT.md`, `DESIGN.md`, `design.json`) from derived exports (`tokens.css`, `tokens.json`, Tailwind themes, theme files) and runtime evidence.
**Sanctioned class selectors** collect backticked class names in `DESIGN.md` that are not condemned by negative headings or local clause patterns.
**Yet Another Markup Language (YAML)** subset parsing reads nested mappings and scalar values without sequences, flow collections, anchors, aliases, tags, or block scalars.
**JavaScript Object Notation (JSON)** encodes the sidecar and workspace configuration files.
See [Story 09](../STORY.md).

## Domain models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Design root location | Captures resolved start directory, discovered `DESIGN.md` path, context directory, boundary status, and monorepo ownership verdict. | Record resolver |
| Design frontmatter record | Holds closed top-level groups (`name`, `description`, `world`, `colors`, `typography`, `rounded`, `spacing`, `components`) parsed from the YAML subset. | Record parser |
| Design sidecar extension | Stores schema version 2 extensions (`colorMeta`, `typographyMeta`, `roundedMeta`, `shadows`, `motion`, `breakpoints`), component snippets, narrative, and staleness flag. | Record parser |
| Sanctioned class selector list | Preserves up to 64 unique declared class selectors in document order after filtering condemned names. | Selector extractor |
| Design artifact provenance | Tracks artifact role (normative, derived, consumer, setting, brief, or evidence), source link header, and regeneration order. | Artifact manager |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Upward discovery locates `DESIGN.md` in a fixed file and subdirectory order and stops at project, home, and filesystem boundaries unless an owning monorepo root applies. |
| L2 | Linkage | Frontmatter parsing accepts only the closed YAML mapping and scalar subset while `design.json` supplies non-frontmatter extensions without duplicating raw token values. |
| L3 | Ordering | Normative authority flows strictly from `PRODUCT.md` to `DESIGN.md` and `design.json` to derived token files, flagging a stale sidecar whenever `DESIGN.md` is more than 1000 milliseconds newer. |
| L4 | Filtering | Sanctioned class-selector extraction collects backticked class names in document order while removing any selector condemned by a heading chain or local clause. |
| L5 | Atomicity | Absence of a `DESIGN.md` record produces `not-applicable` across all design-system checks rather than a passing result. |

## Scenarios

```gherkin
Feature: Design record discovery and sidecar parsing

  Rule: Upward discovery locates DESIGN.md in a fixed file and subdirectory order and stops at project, home, and filesystem boundaries unless an owning monorepo root applies

    Scenario: Resolve start directory and check root, .agents/context, and docs in fixed filename order
      Given a target path that is an existing directory, an existing file, a missing path with an extension, or a missing path without an extension
      And ancestor directories hold Design.md, design.md, or fallback copies inside .agents/context and docs
      When I run upward design record discovery
      Then discovery resolves the start directory accurately and checks DESIGN.md, Design.md, and design.md in directory root before .agents/context and docs
      And discovery returns the first matching file and its context directory

    Scenario: Stop at project boundaries, home directories, and filesystem roots without leaking across separate projects
      Given a target resides inside a repository or package marked by .git, package.json, or .impeccable with no DESIGN.md
      And an unrelated parent directory or home directory contains a DESIGN.md
      When I run upward design record discovery including symlinked home paths
      Then discovery stops at the project boundary or home directory
      And it never inherits the unrelated parent or home DESIGN.md

    Scenario: Inherit an ancestor DESIGN.md only when an owning monorepo root matches without negation
      Given a bounded package sits under a monorepo root holding .impeccable projectRoots, package.json workspaces, lerna.json, pnpm-workspace.yaml, or an apps/packages directory
      And a sibling package is excluded by a negation pattern or sits outside positive workspace patterns
      When I evaluate monorepo ownership with .impeccable patterns tested before package-manager patterns
      Then the owned package inherits the monorepo root DESIGN.md while negations win within a group
      And the excluded or stray package does not inherit the root DESIGN.md

  Rule: Frontmatter parsing accepts only the closed YAML mapping and scalar subset while design.json supplies non-frontmatter extensions without duplicating raw token values

    Scenario: Parse nested YAML subset mappings and scalars while ignoring unsupported sequence and block-scalar syntax
      Given a DESIGN.md frontmatter delimited by --- lines contains nested mappings, quoted escapes, numbers, booleans, null, comments, and unsupported sequence or block-scalar lines
      When I parse the frontmatter with the custom YAML subset parser
      Then nested mappings, escaped strings, numbers, booleans, and null values parse deterministically in key insertion order
      And sequence lines, flow syntax, anchors, tags, and block scalars are not treated as sequences or nested blocks

    Scenario: Resolve design.json sidecar in fixed path order and load extensions without duplicating frontmatter primitives
      Given a resolved design root with candidate sidecars at .workbenches/<workbench>/design/core/design.json, <design root>/DESIGN.json, and <DESIGN.md directory>/DESIGN.json
      When I load the first existing sidecar
      Then the loader selects the highest-precedence existing sidecar and reads colorMeta, roundedMeta, shadows, motion, breakpoints, components, and narrative
      And sidecar entries extend frontmatter tokens without redefining raw primitive values

  Rule: Normative authority flows strictly from PRODUCT.md to DESIGN.md and design.json to derived token files, flagging a stale sidecar whenever DESIGN.md is more than 1000 milliseconds newer

    Scenario: Enforce normative precedence and regeneration headers on derived artifacts
      Given a project has PRODUCT.md, DESIGN.md, design.json, derived CSS or JSON or Tailwind exports, and component code
      When an artifact update or hand-edit check runs
      Then DESIGN.md and design.json remain normative while derived exports carry source headers naming DESIGN.md and regenerate from it
      And hand edits to derived exports are flagged as overwritten on regeneration rather than editing DESIGN.md backward

    Scenario: Mark the sidecar stale when DESIGN.md modification time exceeds sidecar time by more than 1000 milliseconds
      Given DESIGN.md has a modification timestamp 1500 milliseconds newer than the resolved design.json sidecar
      And a second pair differs by 500 milliseconds
      When I evaluate sidecar freshness
      Then the 1500-millisecond pair marks the sidecar stale for regeneration
      And the 500-millisecond pair remains fresh

  Rule: Sanctioned class-selector extraction collects backticked class names in document order while removing any selector condemned by a heading chain or local clause

    Scenario: Extract up to 64 unique backticked class selectors in document order under neutral or dual headings
      Given DESIGN.md prose under Overview and Do's and Don'ts mentions backticked class selectors alongside file names and hex literals
      When I extract declared component selectors
      Then valid plain class selectors are collected in first-appearance order up to 64 entries after stopping collection at 128 total names
      And non-class spans and multi-class strings are ignored

    Scenario: Condemn selectors under negative headings or inside negative local clauses
      Given DESIGN.md mentions a class selector under an Avoid heading, after instead of or rather than or as opposed to, or inside a clause with deprecated or never
      And the same selector also appears in a positive sentence elsewhere in the document
      When I extract declared component selectors
      Then condemned selectors are removed from the declared list globally
      And only uncondemned sanctioned selectors remain in the output

  Rule: Absence of a DESIGN.md record produces not-applicable across all design-system checks rather than a passing result

    Scenario: Return not-applicable when no DESIGN.md is discovered before a project boundary or root
      Given a target directory has no DESIGN.md inside its project boundary or owning monorepo root
      When I evaluate any design-system token check
      Then every check returns not-applicable stating that no design system record exists
      And no check reports pass
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Discover design root | Behaviour | A caller inspects a file or directory target. | Walks upward following fixed filename, fallback directory, boundary, and monorepo ownership rules. |
| Parse frontmatter and sidecar | Behaviour | Discovery returns a `DESIGN.md` path. | Parses the closed YAML subset, resolves the first existing sidecar, checks 1000-ms staleness, and extracts sanctioned selectors. |
| Enforce artifact precedence | Behaviour | `DESIGN.md` changes or derived files are checked. | Marks stale sidecars and derived files for regeneration without mutating upstream authority backward. |

## Scope

This feature owns upward `DESIGN.md` path resolution, boundary and monorepo ownership evaluation, YAML subset parsing, `design.json` sidecar lookup and staleness detection, normative vs derived artifact precedence, sanctioned class-selector extraction, and `not-applicable` reporting when no record exists.
It excludes token allowlist matching (`design-system-font`, `design-system-font-size`, `design-system-color`, `design-system-radius`), color-space math, and drift loop execution.

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Upward discovery never crosses a `.git` repository boundary or home directory unless an owning monorepo root explicitly includes the bounded path. |
| I2 | `PRODUCT.md`, `DESIGN.md`, and `design.json` never take token values from derived exports or component code. |
| I3 | A class selector condemned once anywhere in `DESIGN.md` never remains in the sanctioned selector output. |
| I4 | Missing `DESIGN.md` records always return `not-applicable` and never return `pass`. |
