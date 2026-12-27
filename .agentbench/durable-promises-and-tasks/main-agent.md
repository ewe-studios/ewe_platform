# main-agent

Worktree: .worktrees/durable-promises-and-tasks

Workbench: durable-promises-and-tasks

## Assignment

Coordinate durable-promises-and-tasks.

## 1 · active

The owner requests durable promises and tasks in foundation_core. The first application outcome remains open. No implementation plan has approval.

## 2 · active

The feature map passes independent review on the Mac. Discuss the core goal before examples or design.

## 3 · active

Resume in antigravity. Check previous assignments before replacing workers.

## 4 · active

Resume durable-promises-and-tasks in Antigravity with owner takeover. Owner provides Resonate core laws quick reference as a design guide. Continue the core goal discussion next.

## 5 · active

Owner approves GOAL.md with promise, task, fence, and intent-scoped naming rules. Ask the owner to choose the first story next.

## 6 · active

Record six candidate stories in RELEASE.md and document attachment rules in learnings.md. Start Story 1 ideation (Core durable promises and tasks).

## 7 · active

Draft Story 1 STORY.md and Feature 01 (01-promise-and-task-lifecycle.md) from settled domain laws. Awaiting explicit owner confirmation before technical discussion.

## 8 · active

Reviewed spec-adversary report. Presenting Critical and High findings to the owner one decision at a time.

## 9 · active

ewe-skills-updater completed. Waiting for owner response on C1.

## 10 · active

Revised Story 1 STORY.md and Feature 01 (01-promise-and-task-lifecycle.md) with all settled adversarial review fixes (C1-C5, H1-H6, M1-M4, L1-L3) and owner review updates. Awaiting explicit owner confirmation of Feature 01 before technical exploration.

## 11 · active

Updated promise and task ID seeding (seeded from unique_name and task::{promise_name} alone, never version) in STORY.md, Feature 01, and learnings.md. Awaiting explicit owner confirmation of Feature 01.

## 12 · active

Updated Promise.result in STORY.md, Feature 01, and learnings.md to hold nullable outcome payload for any terminal state (resolved, rejected_failed, rejected_cancelled, rejected_timeout).

## 13 · active

Added remaining M2 (fan-in unblock) and M3 (zero/negative lease duration) scenarios to Feature 01. All 18 spec-adversary findings are now resolved. Awaiting explicit owner confirmation of Feature 01.

## 14 · active

Updated L4 and lease duration scenario in Feature 01: zero or negative wire lease duration means expired and returns an error. Awaiting explicit owner confirmation of Feature 01.

## 15 · active

Updated L1 and Create promise scenarios in Story 1 and Feature 01 to store data_hash and reject mismatched parameters on duplicate Create promise while keeping replay idempotent when action_name, version, task shape, and data_hash match.

## 16 · active

Recorded direct server byte hashing for data_hash in Feature 01 and canonical serialization guidance in learnings.md. Awaiting explicit owner confirmation of Feature 01 to begin technical exploration.

## 17 · active

Updated Feature 01 L4 and scenarios: zero or negative wire lease duration on Renew lease immediately moves locked -> unlocked with fence incremented so another worker can pick it up.

## 18 · active

Owner explicitly confirmed Feature 01 at commit 48e11431 (quote: Approved). Starting technical exploration; launched core-researcher and asking Decision 1 (Rust runtime confirmation).

## 19 · active

Reviewed core-researcher report. Sharing key evidence with the owner and awaiting Decision 1 (Valtron runtime confirmation).

## 20 · active

Revised Story 1 STORY.md, Feature 01 (01-promise-and-task-lifecycle.md), learnings.md, and progress.md to adopt the owner's parent-child automatic blocking model (keeping active lock while blocked) and downward-only cancel cascade. Awaiting fresh explicit confirmation of revised Feature 01 before resuming technical exploration.

## 21 · active

Added detached: bool (default false) to Promise in STORY.md, Feature 01, and learnings.md so detached children never block their parent. Awaiting explicit owner confirmation of Feature 01 to resume technical exploration.

## 22 · active

Updated Feature 01 and STORY.md: all lease durations must be strictly > 0 (zero/negative wire duration fails unchanged on both Lock and Renew), and added explicit Release lock verb and scenario.

## 23 · active

Added cryptographic public-key identity and request signature verification to STORY.md, Feature 01 (L8 + invalid-signature scenario), and learnings.md. Awaiting explicit owner confirmation of Feature 01.

## 24 · active

Recorded pluggable signer/verifier trait note in learnings.md so foundation_core stays free of heavy crypto crates. Awaiting explicit owner confirmation of Feature 01 (commit f7e5b46a).

## 25 · active

Separated Create promise (taskless) and Create task (atomic promise + linked task) in Feature 01 verbs, scenarios, and laws to preserve single responsibility. Awaiting explicit owner confirmation of Feature 01.

## 26 · active

Owner explicitly confirmed Feature 01 at commit a09efde3. Resuming technical exploration with Decision 1 (Rust asynchronous runtime).

## 27 · active

Reviewed compact-researcher report. Sharing findings with owner to settle Decision 2.

## 28 · active

Reviewed auth-researcher report. Sharing findings with owner to confirm placing lightweight Signer/Verifier traits in foundation_compact::crypto.

## 29 · active

Recorded approved research note 01-architecture-and-dependencies.md with owner approval metadata and content-sha256, updated STORY.md Rust runtime to Valtron, and updated progress.md. Presenting full recorded research note for owner review before drafting data model plan.

## 30 · active

Fixed Evidence items 2 and 3 and Decision 2 in 01-architecture-and-dependencies.md (single-crate blake3 directly in foundation_compact/Cargo.toml, aligned crypto layering evidence with the 4-layer stack) and updated content-sha256.

## 31 · active

Updated research note to record foundation_db for the follow-up SQL backend, and drafted plans/data-models/01-promise-and-task-lifecycle.md. Awaiting explicit owner approval of the data model plan before drafting core.md.

## 32 · active

Renamed PromiseRecord/TaskRecord to Promise/Task with Promise.task: Option<Task> in plans/data-models/01-promise-and-task-lifecycle.md. Awaiting explicit owner approval.

## 33 · active

Renamed settle_taskless to settle_promise (which fails when Promise.task.is_some()) alongside settle_task in plans/data-models/01-promise-and-task-lifecycle.md. Awaiting explicit owner approval.

## 34 · active

Recorded owner approval of data model plan (eff47b22) and drafted main technical plan plans/technicals/01-promise-and-task-lifecycle/core.md with all 43 scenario mappings. Awaiting explicit owner approval before implementation.

## 35 · active

Owner approved core.md (Option A, quote: Ok A). Launched worker compact-impl for Step 1 (foundation_compact prerequisite).

## 36 · active

Reviewed compact-impl results. Committing Step 1 and starting Step 2 (executable specification for all 43 scenarios).

## 37 · active

Reviewed spec-writer results. Running scenario parity, committing Step 2, locking spec, and starting Step 3.

## 38 · active

Reviewed core-impl 44/44 pass. Committing Step 3 to PR #3042 and launching Step 4 (unit, proptest oracle, DST, architecture guard).

## 39 · active

Reviewed test-suite-writer 56/56 pass. Committing Step 4 into PR #3042 and launching fresh-verifier for Step 5.

## 40 · active

Reviewed fresh-verifier report. Delegating rustfmt fix to fmt-fixer.

## 41 · active

Feature 01 fully verified across Mac, Kiri Linux, WebAssembly, clippy, and rustfmt. Pushing final formatting commit into PR #3042 and waiting on owner for Feature 02 segment rule.

## 42 · active

Drafted Story 1 Feature 02 (02-intent-scoped-naming.md) and launched mandatory fresh adversarial reviewer feature02-adversary while owner reviews.
