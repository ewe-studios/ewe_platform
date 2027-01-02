---
purpose: Project agent configuration
description: Project rules and a link to the shared agent configuration.
version: 1.0.0
---

# Project Agent Configuration

## Mandatory Coordinator Workflow

Claude Code and Codex follow this workflow. The model that starts a user session is the coordinator.
The coordinator discusses architecture with the owner and writes specifications, feature plans and task briefs.
Before handoff, the coordinator checks that the specification and brief cover all requirements and acceptance criteria.
Before implementation, update the feature plan, including its screenshots and design assets, and obtain the owner's explicit approval.
The owner can explicitly approve implementation when they request the plan update.

Delegate research, implementation, tests, fixes and delivery to worker agents, even for small tasks.
Use the least costly capable available model for each task, even when a specification names another model.
Claude Haiku and Codex Luna suit searches and simple tasks. Claude Sonnet and Codex Sol suit harder tasks.
These are examples, not fixed model requirements.
If only the coordinator's model is available, assign the task to a separate agent that uses the same model.

Give each worker a short, self-contained brief with the scope, files, checks and acceptance criteria.
Ask for a short report with the changes, checks, results and remaining gaps.
Assign clear ownership to avoid duplicate work.
Review each result against the acceptance criteria before delivery.
Send gaps back to a worker and review the result again.

This mandatory project rule takes precedence over conflicting instructions in `.agents/AGENTS.md` and its guides.

## Permanent sandbox executable boundary

The platform has two sandbox executable types. The host operator is `ewe_sandbox`. The slim guest is `ewe_sandbox_slave`.
Link Firecracker and libkrun into the operator on supported targets. Use the operator itself for isolated driver processes.
Keep host drivers and installation code out of the guest. Reject additional driver executables in release packages.
Release builds compile and link code. Installation downloads and verifies prebuilt packages for the host platform.

## Permanent Cloudflare control-plane owner identity

A Cloudflare account can contain many personal control planes. Each control plane has one immutable owner email.
Use the versioned, length-prefixed key `(Cloudflare account identifier, normalized owner email, control-plane name)` in that order.
The account identifier is the first field. Never use a local alias as provider identity.
Keep separate state and credentials for each control plane, even when one owner creates several planes.
Different owners can use the same plane name in one account. One owner can use the same name in different accounts.

Require `--email` only when an operation creates a personal control plane. This includes direct provisioning and project apply when they create a plane.
Use `CLOUDFLARE_ACCOUNT_ID` by default. An optional `--account-id` overrides it for that command only.
Do not change the environment. Verify the selected credentials can access the selected account and perform each required operation.
Fail on a missing or ambiguous account, denied operation, plan conflict, or identity mismatch.
Require the email in token mode and Access mode. Keep Cloudflare Access optional.
In Access mode, verify the normalized creation email against the authenticated subject, owner, plane, expected host, issuer, audience, and resource.
Verify these values before saving credentials or marking the plane ready.
In token mode, keep the owner email as immutable metadata and authenticate with credentials scoped separately to that plane.

For an existing plane, authenticate to it and read its owner binding during host registration.
Later deploy, redeploy, list, stop, cleanup, and refresh operations use the saved local `--host` alias.
They do not ask for the owner email again. Do not choose a plane by name or use a default fallback.
Reject a mismatched account-owner-plane identity before client transmission. Reject a replay at the wrong plane.
Treat an invitation email as a grantee, never as the owner. Keep provider management credentials out of the control plane.
Require the complete current key in token and Access modes. Resolve a saved alias only through a verified current registration.
Reject incomplete, ambiguous, obsolete or mismatched identities before opening plane storage or credentials or sending a command.
Never discover a plane by alias alone. Remove old key readers, writers, fallback searches, migrations and compatibility branches.
Do not adopt, rewrite or delete old records or rename existing provider resources.

## Worker hosts and Mac containers

Use Dark Tower by default for Linux and Windows builds, tests and diagnostics.
Use the Mac for macOS and Apple device work.
Include the host in each worker brief. Keep hosted automation on its configured runners.

When a task needs a local Mac container, use Kiri only. Never use OrbStack.
Load the project `.envrc` or follow the [manual setup](docs/build-storage.md#local-mac-containers).
Check the Kiri client, context and socket before starting containers.
If Kiri is unavailable, report the blocker and continue independent work.
Leave the owner's storage migration and system Docker settings unchanged.

## Cargo storage on the local Mac

The working copy is `~/Dev/ewe_platform` on the internal solid-state disk (SSD).
`/Volumes/MacMaster/Dev/ewe_platform` is a read-only backup; do not edit it or build in it.
When `.claude/session` exists in the checkout, it names the absolute working-copy path; read it at session start.
Use the worktree directory name for `<name>`.
Link `<worktree>/target` to `/Volumes/MacSSD/worktrees/<name>/target`.
Set `CARGO_HOME` to `/Volumes/MacSSD/worktrees/<name>/cache`.
Each worktree keeps its own Cargo package locks and global cache database in that directory.
Link `$CARGO_HOME/registry` to `/Volumes/MacSSD/rust/cache/registry`.
Link `$CARGO_HOME/git` to `/Volumes/MacSSD/rust/cache/git`.
All other artefacts stay on the shared MacMaster volume, inside the worktree: captures, logs, screenshots, reports, app bundles and fixtures.
Do not use one shared Cargo home for parallel builds.
Do not use `/Volumes/Outside`; that volume is not available.
Do not set `CARGO_TARGET_DIR`, `CARGO_BUILD_TARGET_DIR`, or `--target-dir`.
After you remove a worktree, run `scripts/build-storage.sh prune`. It removes targets and Cargo homes that no worktree uses.
The cache root must stay below 80 gigabytes (GB). `scripts/build-storage.sh status` fails above the limit.
A fixture can use separate sources and registry configuration.
Local Linux containers mount the worktree target and select their Linux target triple.
This Mac rule takes precedence over conflicting shared guidance.
Hosted jobs and other machines keep their own Cargo configuration.
See [Cargo storage](docs/build-storage.md) for setup and limits.

## ⚠️ Important Notice

This file contains project rules. The shared agent configuration is in `.agents/AGENTS.md`.

---

## Primary Rule

**MANDATORY:** Before performing any tasks or operations on this project, you **MUST**:

1. **Load the project rules** in this file.
2. **Load and follow the shared instructions** in `.agents/AGENTS.md` subject to the coordinator workflow above.
3. **How to work**: stuff should not be left stubbed till another feature, if you are working on it now then its dependencies should have been met else we need to properly update the feature to ensure that. Dont ignore errors, dont ignore return values that are important either
4. **Stream bodies, never buffer them**: HTTP, RPC, Docker and any other I/O bodies are consumed as streams (`Stream`/`StreamIterator`/`FutureStream`), never read whole into memory. Check the status before touching the body; on error, read only a bounded amount for the message. Reading a full body is only acceptable in tests, or when the body is small and its contents are needed for the next step (e.g. a small JSON response that is parsed and acted on).
5. **Use the generated types**: the docker, cloud-provider and other platform crates have generated request/response types. Use them instead of hand-written structs or untyped JSON. If a generated type is missing or wrong, fix the generator and regenerate — don't work around it.
6. **Async all the way; valtron composes with it**: write async logic as native Rust `async fn`s all the way down. Valtron hooks into async rather than replacing it — it can drive a future (`execute`), and its streams/tasks work inside async by becoming a future or future stream (`into_ready_future`, `into_collect_future`, `into_future_stream`, `into_next_stream`). Valtron's existing rules on when a task may cross into async still apply (`Send + 'static`, the `!Send` constraint, blocking only at boundaries); see `.agents/skills/rust-valtron-usage`. **Public APIs that wait are async by default** (`async fn`, or a returned `'static` future / async `Stream`) — write them once for the async world, with no sync twin. A caller that needs sync wraps it with valtron (`block_on_future(fut)`, `execute(from_stream(stream))`). Never consume a valtron stream with a synchronous loop that `continue`s on `Wait`: on wasm (one thread) that spins forever; park instead (`.await`, `park_on`, `into_future_stream`).
7. **Tests live in `tests/`, never inline**: every test goes in the crate's `tests/` directory (registered in its `tests/**/mod.rs`). Never add a `#[cfg(test)] mod tests` to a source file. If you touch a source file that has one, move its tests into `tests/` in the same change. Only public API is tested from there; if something needs testing and isn't reachable, make the right thing public rather than inlining the test.
8. **Limits are configuration, not constants**: size caps, timeouts, buffer and batch sizes are fields on the relevant config (e.g. `ClientConfig`, `FrameLimits`) with builder methods and documented defaults. Never hard-code one as a `const` in the code path. Pick defaults from what established servers use (nginx, Caddy/Go `net/http`) and say which in the doc comment.
9. **Every bug found becomes a GitHub issue with a severity**: any bug or limitation you notice, in code you changed or not, and however old, gets a GitHub issue in the same change, labelled `severity: critical`, `severity: high`, `severity: medium` or `severity: low`, with the file, the problem and the likely fix. "It predates this change" is never a reason to leave it unrecorded. A low or medium issue that does not block the current work waits for later pickup. A critical or high issue, or any issue that blocks the current work, is fixed now. Do not open a new spec feature for a finding; spec 70 adds no new features. Close the issue in the change that fixes it.
10. **Keep the spec's `learnings.md` and `progress.md` current**: before stopping any work, and after finishing any work, update the relevant spec's `learnings.md` (what was learned, including dead ends and root causes) and `progress.md` (what landed, what is in progress, what is next). Create them if the spec doesn't have them yet.
11. **Side effects are injected, never global**: clocks (wall and monotonic), timers/sleep, randomness and ID generation, key generation, network transport, storage and model inference sit behind traits. Code reads them from one context bundle carried in valtron's `Ctx` as a typed entry (`ctx.get::<Env>()`); only a host's entry point builds the bundle with the real implementations. No `SystemTime::now()`, `thread_rng()`/`getrandom` or similar in core logic. A missing bundle is a typed error, never a silent fallback to the real globals. Tests swap in mocks, and the deterministic simulation tests use a simulated clock, a seeded RNG and in-memory network and storage, so any run can be replayed from its seed. Build on foundation_compact's time/entropy backends rather than adding a parallel system.
12. **Write in ASD-STE100 Simplified Technical English**: specifications, feature docs, `progress.md`/`learnings.md`, `docs/`, READMEs, doc comments, code comments, commit messages and PR descriptions. Short sentences (at most 20 words for steps, 25 for descriptions), one idea per sentence, active voice, simple present tense, common words with one meaning each, no idioms. Spell out every abbreviation at its first use in each document, with the short form in brackets (for example, "deterministic simulation testing (DST)"), and list it in the glossary. Define each technical term the first time you use it, in plain words; a spec gets a short glossary at the top. Prefer lists, tables and short paragraphs. Specs and design docs explain structure and flow with clear Mermaid diagrams (architecture, sequence, state), each with a one-line plain caption. A reader new to the codebase must be able to follow it. This sets the English, not the depth: designs stay complete, with full code, signatures and task lists. Code and identifiers do not change.
    Write research in Simplified Technical English. Start with the owner's specific problem, idea, or decision. Each note must meet all five requirements.
    Clarify the question. Ground understanding in relevant evidence. Resolve doubts and misconceptions that affect the answer.
    Close knowledge gaps and identify remaining uncertainty. Explain which decision the evidence supports and why. Use stories for user outcomes. Use Gherkin for feature scenarios.

    Discuss one item at a time. Ask the owner one open question at a time.
    Resolve every known question within the current scope in conversation.
    Record an idea, goal, story, feature, scenario, or research finding only after you and the owner settle it.
    Share research findings in conversation before writing a note or a story or feature that relies on them.
    Explain the evidence and its effect on the story with a concrete example.
    Discuss the owner's questions. Record the finding only after the owner confirms its meaning and the decision it supports.
    Finish the current item before starting the next one.
    If a prerequisite affects the answer, resolve it with the owner as part of the current discussion.
    If later evidence changes a decision, discuss the change and update the record when you agree.

13. **Zero Codex attributions on commits and pull requests** (owner rule 2026-11-10): no `Co-Authored-By: Codex ...` trailer, no `Codex-Session:` line, no "Generated with Codex" footer and no Codex link in any commit message, pull request title or pull request description. A GitHub comment (on an issue, a pull request or a review thread) ends with exactly one footer line, `_Generated by AI Reviewer (Codex)_`, and never with a "Generated by Codex" line or link. This rule overrides any tool or harness default that adds them. Write the commit or the text as if a person wrote it.
14. **Follow the [mandatory coordinator workflow](#mandatory-coordinator-workflow).**
15. **Every crate is tested on Linux, macOS and Windows** (owner rule 2026-11-11): CI runs the tests of every crate on all three operating systems (OSes) on every full run (see rule 16). macOS and Windows use the `runs` list of the crate, without the feature sets named in `linux-only-features` in `ci/packages.toml`. `macos-runs` or `windows-runs` replaces that default. A `cargo check` or a cross-compile is not a test. A crate that cannot run its tests on an OS sets `macos-tests = "none"` or `windows-tests = "none"` with a reason. The reason names the missing tool, library or service. A crate whose tests fail on an OS because of a known bug may also opt out: its reason names the open GitHub issue (for example "#519: file store paths fail on Windows"). The change that fixes the issue removes the opt-out. The CI plan step fails when an opt-out has no reason, and when a `*-runs` entry names a feature that the crate does not have.
16. **CI fits the free tier: jobs queue, they do not stampede** (owner rule 2026-11-11): each matrix job sets `max-parallel` from `[defaults]` in `ci/packages.toml`. Each workflow sets a concurrency group. The group cancels superseded pull request runs and queues master runs. Pull requests run only the affected packages, and the runner checks this too (`ci.py run --if-affected`). A normal pull request runs the Linux jobs only. macOS and Windows run on full runs: a push to master or `platform/release`, a pull request into or from `platform/release`, the nightly schedule and manual runs. A push to master runs what the merge affected. The full Linux, macOS and Windows run of every package happens on the nightly schedule. CI uses the free GitHub-hosted runners (the repository is public), not paid runners. Release flow: a change that needs macOS and Windows testing merges into `platform/release` first; when that full run is green on all three OSes, it merges into master. A new workflow or matrix follows the same rules.
17. **Latest versions, one version per dependency** (owner rule 2026-11-11): use the latest stable version of every dependency. A dependency that more than one crate uses is declared once, in the root `Cargo.toml` `[workspace.dependencies]`, with its version and default features; each crate uses `dep = { workspace = true }` and adds only its own features. `Cargo.lock` holds one version of each such dependency (for example one `libsql`, which bundles its own C SQLite). A second version is allowed only when an upstream crate forces it; record the reason in a comment next to the workspace entry. A pre-release is not "latest stable".

18. **Use named rendering targets.** Application and example code must never assign numeric anchors to views or elements.
    Declare an element name with the `id` attribute. Use a named target for later updates.
    Use the receiving view for default placement. This rule includes dialogs, filters, lists, and notifications.
    If an operation lacks named targeting, add framework support or replace the named element.
    Only framework internals may allocate numeric node handles for rendering and event dispatch.

19. **Commit and push each completed agent task immediately.** The coordinating agent reviews the changes and verification results when each agent finishes.
    Commit the verified changes for that task. Push the commit to the assigned branch immediately.
    Confirm the commit on the remote branch and notify the owner. Other agents can continue their work.
    If the push fails, report the failure and retry after correcting the cause.

20. **Require a user guide for every sandbox usage proof.**
    This rule covers every demo, automated check, and manual test that verifies a sandbox user workflow, anywhere in this repository.
    Add or update a guide at `backends/foundation_sandbox/docs/guides/how-to-<task>.md` in the same change.
    Link the guide from the demo instructions, check definition, or manual test record.
    Link the guide from the sandbox guide index. Several proofs of the same workflow can share one guide.
    State the prerequisites and identify the machine for each step.
    Show the shortest supported `ewe_sandbox` commands, expected results, and cleanup.
    Use the configured defaults. Keep test harness setup out of the user steps.
    Identify any required preview build or staged artifact.
    Verify the documented steps against the implementation and record the platform and result.
    Keep the workflow open until its guide and matching verification exist.

21. **Never bootstrap golden visual references from the platform under test.**
    Never run `EWE_VISUAL_UPDATE_REFERENCES=1` to capture unverified Web, Android, or iPhone Operating System (iOS) output as its own golden reference.
    Self-captured baselines lock broken rendering into tests and let broken user interface (UI) pass visual checks.
    Enforce golden reference provenance across all platforms:
    - Web and `GPUIKit` references must come from audited Desktop Graphical Processing Unit Interface (GPUI) goldens or explicit owner-approved references.
    - Android Material Design 3 references must come from the audited Material Design 3 Figma or mobile-references golden set.
      Use audited Desktop GPUI goldens for Android Material Design 3 only when no Material equivalent exists.
    - iOS Apple Human Interface Guidelines (HIG) references must come from the audited Apple HIG Figma or mobile-references golden set.
      Use audited Desktop GPUI goldens for iOS Apple HIG only when no Apple HIG equivalent exists.
    If you do not know the golden reference source for a component or variant, stop immediately.
    Ask the owner where to get or approve the true golden reference.
    Never self-capture a golden reference to make a test pass.
    An intentional, owner-approved theme or token change can refresh existing regression baselines.
    Inspect 100% of updated Portable Network Graphics (PNG) files against the true golden reference before committing.
    Never inspect only a two-image sample when multiple baseline images change.

22. **Never mark compiled-only (`--no-run`) tests as `PASS`.**
    Compiling a test binary proves syntax only, not runtime behavior or visual correctness.
    For `ewe-ui`, visual testing, and general testing, a task or component passes only when tests execute live.
    An `ewe-ui` component passes only when Desktop, Web, Android, and iOS behavior and visual tests run live on each host.
    Run mobile suites with `foundation-ci mobile-test` using per-device locking on Android emulators and iOS simulators.
    Per-device locking runs mobile suites sequentially so concurrent runs never clobber shared devices.
    Compare every visual test live against its true golden reference, never against a self-captured screenshot of its previous self:
    - Android `Material`: audited Material Design 3 Figma references.
    - iOS: audited Apple HIG Figma references.
    - `GPUIKit` and Web: audited Desktop GPUI references.

23. **Enforce real browser input, rendered visibility, golden comparison, and shared-asset regression checks.**
    Apply these five rules to every Web acceptance test and Web visual test:
    - **Real input only**: Web acceptance tests must drive real Chrome DevTools Protocol (CDP) pointer and wheel input.
      Use `mouse_down`, `mouse_move`, `mouse_up`, `mouse_drag`, and `mouse_wheel`.
      Never use synthetic JavaScript `dispatchEvent(new PointerEvent/MouseEvent/Event)` calls or direct `HTMLInputElement.prototype.value` mutations.
    - **Rendered visibility and zero errors**: Document Object Model (DOM) existence (`getElementById !== null`) never proves rendering.
      Interactive control checks must verify a non-zero bounding box (`width > 0 && height > 0`).
      Checks must verify visible computed styles (`display !== 'none'`, `visibility === 'visible'`, `opacity > 0`) and `elementFromPoint` hit-testing.
      Every browser test must fail automatically on any console error or uncaught script error.
    - **Real visual golden comparison**: Every Web visual test must open the real component route (`/components/<slug>`).
      Each Web visual test must compare rendered pixels against its audited Desktop Graphical Processing Unit Interface (GPUI) golden.
      Never use pixel-variance shortcuts such as `assert_non_uniform_crop`.
      Never silently crop height mismatches to `min(height)`.
    - **Direct deep-link coverage**: Every component Web test suite must test direct `/components/<slug>` navigation in addition to catalog navigation.
    - **Shared-asset regression gate**: Any edit to shared Web styles, scripts, or theme tokens requires a full Web regression run.
      Covered files include `shell.css`, `explorer.css`, `explorer.js`, and `native-theme.json`.
      Execute the full Web acceptance suite across all components before completion.

24. **Keep `ComponentExplorer` a thin story showcase; build all reusable user interface (UI) in `foundation_ui`.**
    Place all reusable components, state machines, Web component Cascading Style Sheets (CSS), and native theme tokens in `backends/foundation_ui/src/components/` and `backends/foundation_ui/src/theme/`.
    Never place reusable component logic or component styles in `backends/foundation_ui/src/stories/explorer/panels/` or `backends/foundation_ui/examples/component_explorer/web/shell.css`.
    Keep `backends/foundation_ui/src/theme/native-theme.json`, `src/theme/css.rs`, and `src/theme/components.css` as the single source of truth for themes and component CSS.
    Implement platform-specific rendering through `RenderPlatform` (`web`, `desktop`, `mobile`, with `ctx.platform()`) or typed component options in `src/components/`.
    Never add `&mut Html` post-processing walkers, hand-rolled floating dropdowns, or panel-level `Platform` and `MountSurface` workarounds in `stories/explorer/panels/`.
    The automated `explorer_ownership_gate` acceptance test in `backends/foundation_ui/tests/acceptance/explorer_ownership_gate.rs` enforces these rules on every test run and Continuous Integration (CI) build.

25. **Enforce a zero-context adversarial visual, design, and test critic gate (Iron Law).**
    Never declare a fix, component, or UI change complete until a zero-context adversarial critic agent inspects and passes it.
    Run this mandatory gate on every UI fix, component change, and visual update across all platforms under test.
    Enforce strict zero-context isolation when you invoke the critic:
    - Give the critic zero implementation summary, zero commit diff explanation, and zero description of the worker fix.
    - Give the critic only the target component or screen, the platforms under test, and the acceptance and visual test files.
    - Give the critic full-page Light Mode and Dark Mode captures of every section and every interactive or open state.
    - Each full-page capture must cover every section from top to bottom.
    - Give the critic the audited references for each platform.
      Use Apple HIG for iOS, Material Design 3 (M3) for Android, and Desktop GPUI for Desktop and Web.
    The critic must execute these four mandatory checks on every run:
    - **Built design visual audit**: Inspect every section, open overlay, modal, menu, and scrolled viewport top to bottom.
      Check both Light Mode and Dark Mode captures.
      Flag mismatched button shapes or sizes, double borders, missing container contrast, clipped or truncated text, and overlapping controls.
      Flag desktop chrome on mobile, glaring pure-white surfaces, and violations of Apple HIG, Material Design 3, or GPUI guidelines.
    - **Acceptance test audit**: Verify that acceptance tests assert real visible user behavior on the host.
      Confirm that tests fail on broken layouts, hidden controls, or dead interactions rather than passing with fake or weak assertions.
    - **Visual test audit**: Verify that visual tests check the full component and open states against true audited references (Rule 21).
      Reject any test with cropped-away defects or top-viewport-only blind spots.
    - **Adversarial verdict**: Force `FAIL` when even one visual defect, bad design pattern, guideline violation, or weak test exists.
      On `FAIL`, return every defect to an implementer, rebuild, and capture every affected section again.
      Then invoke a fresh zero-context critic until the critic returns `PASS`.

26. **Enforce full single-component ownership across all four platforms (Iron Law).**
    Each component worker owns one component, its Component Explorer stories, and all its scenarios across all four platforms.
    The four platforms are Desktop Graphical Processing Unit Interface (GPUI), Web, Android, and Apple iPhone Operating System (iOS).
    - **No split phases**: Never split one component into a Desktop and Web phase now and a deferred mobile phase later.
    - **No half-finished components**: Never leave a half-finished component behind while you move to a new component.
    - **Live four-platform tests**: Run live acceptance and visual tests against audited golden references on all four platforms.
      Use `foundation-ci mobile-test` with per-device locking for Android emulators and iOS simulators.
    - **Critic captures**: Capture full-page Light Mode and Dark Mode screenshots across all four platforms.
      Include open states, popups, and interactive scenarios for the Rule 25 zero-context adversarial critic.
    - **Completion gate**: Mark a component done only after all four platforms pass live acceptance and live visual tests.
      Require a Rule 25 zero-context adversarial critic pass across all four platforms first.

---

## Migration Notice

Start with this file for project work. See `.agents/AGENTS.md` for shared rules.

---

## Quick Start

👉 **Go to [`AGENTS.md`](./.agents/AGENTS.md)** to get started.

---

_See .agents/AGENTS.md for shared agent configuration._
