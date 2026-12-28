# Data models for design record discovery and sidecar parsing

Link to feature: [Design record discovery and sidecar parsing](../../features/01-design-record-discovery-and-sidecar.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| Design root location | Captures resolved start path, discovered `DESIGN.md` path, context directory, and monorepo boundary state. | Record resolver | L1, L5 |
| Design frontmatter record | Stores closed top-level YAML subset groups parsed from `DESIGN.md`. | Record parser | L2, L5 |
| Design sidecar extension | Stores schema version 2 sidecar path, extensions, components, narrative, and staleness flag. | Record parser | L2, L3 |
| Sanctioned class selector list | Holds deduplicated backticked class selectors allowed by `DESIGN.md` prose. | Selector extractor | L4 |
| Design artifact provenance | Tracks artifact classification, upstream source, and regeneration state. | Artifact manager | L3 |

## Model definition for Design root location

Identity: `(normalized_target_path, cwd, home_dir)`. Unique per target resolution context.
Lifetime: Created during discovery walk; immutable for the inspection run.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| start_dir | Resolved directory where upward walk begins | Absolute directory path | Yes | None | Reject relative or empty path |
| design_root_dir | Directory returned by walk or boundary | Absolute directory path or `null` | No | `null` | Must equal `DESIGN.md` root or owning boundary |
| design_md_path | Matched `DESIGN.md`, `Design.md`, or `design.md` path | Absolute file path or `null` | No | `null` | Must be `null` when `has_design` is `false` |
| context_dir | Directory holding `design_md_path` (`root`, `.agents/context`, or `docs`) | Absolute directory path or `null` | No | `null` | Required when `design_md_path` is non-null |
| has_design | Whether a governing `DESIGN.md` exists | Boolean | Yes | `false` | Must be `true` iff `design_md_path` is non-null |
| monorepo_owned | Whether discovery crossed a boundary via an owning monorepo root | Boolean | Yes | `false` | Never `true` when `home_dir` matched |

Units and precision: File paths are canonicalized for home-directory boundary comparisons (handling symlinks).
Permission rules: Read-only resolver output; never creates missing `DESIGN.md` files automatically.

- **Valid example**: `{ "start_dir": "/repo/apps/web/src", "design_root_dir": "/repo", "design_md_path": "/repo/DESIGN.md", "context_dir": "/repo", "has_design": true, "monorepo_owned": true }`
- **Rejected example**: `{ "start_dir": "/home/user/project", "design_root_dir": "/home/user", "design_md_path": "/home/user/DESIGN.md", "has_design": true, "monorepo_owned": true }` -> Validation error `home_root_forbidden`: home directory is never an owning monorepo root; walk stops before inheriting from home.

## Model definition for Design frontmatter record

Identity: `(design_md_path, content_digest)`. Unique per `DESIGN.md` revision.
Lifetime: Parsed from `DESIGN.md` leading `---` block; immutable per revision.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| name | Project title | String or `null` | No | `null` | Scalar string only |
| description | One-line tagline | String or `null` | No | `null` | Scalar string only |
| world | Optional catalog world identifier | String or `null` | No | `null` | Preserved across refreshes |
| colors | Primitive and semantic color mappings | Map of string key to CSS color string | No | Empty map | Reject non-string token values at check build |
| typography | Role mappings and optional `scale` map | Map of role/scale to properties | No | Empty map | Keys preserved in insertion order |
| rounded | Radius scale mapping | Map of key to length string or number | No | Empty map | Name-to-length scalar entries only |
| spacing | Spacing scale mapping | Map of key to length scalar | No | Empty map | Scalar entries only |
| components | Component sub-token mappings | Map of component variant to 8 allowed keys | No | Empty map | Reject unsupported top-level groups (`motion`, `shadows`, `breakpoints`) |

Units and precision: Preserves key insertion order; numbers match `^-?[0-9]+$` or `^-?[0-9]*\.[0-9]+$`.
Permission rules: Normative source; never overwritten without explicit owner confirmation except first scan over a `SEED`-marked file.

- **Valid example**: `{ "name": "Harbor Ledger", "colors": { "primary": "#b8422e" }, "rounded": { "sm": "4px" } }`
- **Rejected example**: `{ "name": "Harbor Ledger", "shadows": { "low": "0 4px 24px #000" } }` -> Validation error `disallowed_top_level_group`: `shadows` belongs in sidecar `design.json`, not frontmatter; rejected by schema validation.

## Model definition for Design sidecar extension

Identity: `(sidecar_path, schema_version)`. Unique per resolved sidecar file.
Lifetime: Loaded from first existing candidate path; marked stale if `DESIGN.md` mtime exceeds sidecar mtime by more than `1000.0` ms.
Operations: `create`, `read`, `regenerate`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| sidecar_path | First existing path among workbench core, root `DESIGN.json`, context `DESIGN.json` | Absolute file path | Yes | None | Reject non-existent path |
| schema_version | Sidecar schema version | Integer `2` | Yes | None | Reject unsupported schema version |
| md_newer_than_json | Whether `DESIGN.md` mtime > sidecar mtime + 1000 ms | Boolean | Yes | `false` | Triggers regeneration warning when `true` |
| color_meta | Tonal ramps and metadata keyed by frontmatter color key | Map of key to object (`role`, `displayName`, `canonical`, `tonalRamp`) | No | Empty map | Must not contradict frontmatter raw value |
| rounded_meta | Extended radius metadata keyed by token name | Map of key to scalar or object (`canonical`, `value`, `values`, `aliases`, `role`) | No | Empty map | Reject invalid object shape |
| shadows | Shadow definitions with CSS values | List of `{ name, value, purpose }` | No | Empty list | Each entry requires string `value` |
| motion | Motion definitions | List of `{ name, value, purpose }` | No | Empty list | Must stay in sidecar, not frontmatter |
| breakpoints | Breakpoint definitions | List of `{ name, value }` | No | Empty list | Requires string name and value |
| components | Self-contained `ds-` prefixed HTML/CSS snippets | List of 5 to 10 component snippets | No | Empty list | Reject non-self-contained snippets |
| narrative | Verbatim copy of `DESIGN.md` narrative | Object (`northStar`, `overview`, `keyCharacteristics`, `rules`, `dos`, `donts`) | No | Empty object | Must match `DESIGN.md` prose verbatim |

Units and precision: Modification timestamps compared in milliseconds (`ms`) with `1000.0` ms staleness threshold.
Permission rules: Generated from `DESIGN.md`; updated alone when only sidecar is stale.

- **Valid example**: `{ "sidecar_path": "/repo/.workbenches/ui/design/core/design.json", "schema_version": 2, "md_newer_than_json": false, "shadows": [{ "name": "ambient-low", "value": "0 4px 24px rgba(20, 33, 43, 0.12)", "purpose": "Resting shadow" }] }`
- **Rejected example**: `{ "sidecar_path": "/repo/DESIGN.json", "schema_version": 1, "md_newer_than_json": true }` -> Validation error `unsupported_sidecar_schema`: only `schemaVersion: 2` is accepted; sidecar load rejects stale schema v1.

## Model definition for Sanctioned class selector list

Identity: `(design_md_path, content_digest)`.
Lifetime: Derived deterministically from full `DESIGN.md` text; immutable per revision.
Operations: `create`, `read`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| selectors | Deduplicated declared class selectors in first-appearance order | List of up to 64 strings matching `^\.[A-Za-z_][A-Za-z0-9_-]*$` | Yes | Empty list | Reject > 64 entries or un-prefixed names |
| condemned_selectors | Class selectors disqualified by negative heading or local clause | Set of strings matching `^\.[A-Za-z_][A-Za-z0-9_-]*$` | Yes | Empty set | Must have empty intersection with `selectors` |
| collected_cap_hit | Whether combined collection hit the 128-name stop limit | Boolean | Yes | `false` | Stop adding new names after 128 |

Units and precision: Code spans bounded to 1 to 80 characters excluding backtick and newline; output capped at `64` entries after `128`-name collection cap.
Permission rules: Read-only output consumed by component checks such as kicker exemptions.

- **Valid example**: `{ "selectors": [".eyebrow", ".btn-primary"], "condemned_selectors": [".legacy-pill"], "collected_cap_hit": false }`
- **Rejected example**: `{ "selectors": [".eyebrow", ".legacy-pill"], "condemned_selectors": [".legacy-pill"], "collected_cap_hit": false }` -> Validation error `condemned_selector_leaked`: a selector present in `condemned_selectors` must be removed from `selectors`; output is rejected.

## Model definition for Design artifact provenance

Identity: `(design_root_dir, artifact_path)`.
Lifetime: Tracked across establish, export, and drift-check runs.
Operations: `create`, `read`, `regenerate`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| artifact_path | Relative path from design root | Nonempty string | Yes | None | Reject empty path |
| role | Authority classification | Choice of `normative`, `derived`, `consumer`, `setting`, `brief`, `evidence` | Yes | None | Reject unknown role |
| source_header_present | Whether derived file begins with `Generated from DESIGN.md` header | Boolean | Yes | `false` | Required `true` for `derived` exports |
| stale | Whether upstream `DESIGN.md` or sidecar changed more recently | Boolean | Yes | `false` | Derived files must regenerate when `true` |

Units and precision: `role` enforces one-way regeneration direction (`normative` -> `derived` -> `consumer` -> `evidence`).
Permission rules: Derived exports require user notice that hand edits are erased on regeneration.

- **Valid example**: `{ "artifact_path": "tokens.css", "role": "derived", "source_header_present": true, "stale": false }`
- **Rejected example**: `{ "artifact_path": "tokens.css", "role": "derived", "source_header_present": false, "stale": false }` -> Validation error `missing_derived_header`: derived artifact must carry a header naming `DESIGN.md` as source; artifact check fails.

## Relationships and model diagram

```mermaid
erDiagram
    DesignRootLocation ||--o| DesignFrontmatterRecord : locates
    DesignRootLocation ||--o| DesignSidecarExtension : locates
    DesignFrontmatterRecord ||--o| SanctionedClassSelectorList : extracts
    DesignFrontmatterRecord ||--o{ DesignArtifactProvenance : governs
    DesignSidecarExtension ||--o{ DesignArtifactProvenance : feeds
```

One `DesignRootLocation` locates at most one `DesignFrontmatterRecord` and at most one `DesignSidecarExtension`.
When `has_design` is `false`, no frontmatter record, sidecar, or selector list exists, and every token check evaluates as `not-applicable`.
One `DesignFrontmatterRecord` and its `DesignSidecarExtension` govern zero or more derived and consumer `DesignArtifactProvenance` records.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> Missing
    Missing --> Discovered : DESIGN.md found within boundary
    Missing --> NotApplicable : Boundary or root reached with no DESIGN.md
    Discovered --> Loaded : Frontmatter and optional sidecar parsed
    Loaded --> Stale : DESIGN.md mtime > sidecar mtime + 1000 ms
    Stale --> Loaded : Sidecar and derived artifacts regenerated
    NotApplicable --> [*]
```

Every `Discovered` record stays immutable during rule evaluation.
If `DESIGN.md` changes, `Loaded` transitions to `Stale`, requiring sidecar and derived-file regeneration before closing the drift loop.
A parse error or schema violation leaves previously committed records untouched and reports a typed load failure rather than partial derived exports.

## Compatibility requirements

Existing repositories storing sidecars at `<design root>/DESIGN.json` or `<DESIGN.md directory>/DESIGN.json` remain readable alongside `.workbenches/<workbench>/design/core/design.json` in priority order.
Future schema extensions must preserve the closed YAML frontmatter keys (`colors`, `typography`, `rounded`, `spacing`, `components`) and never break `not-applicable` behavior when `DESIGN.md` is absent.

## Owner approval

- **Reviewed revision**: Initial draft
- **Decision**: Pending owner review
- **Date**: 2026-12-23
- **Evidence**: Pending owner sign-off
