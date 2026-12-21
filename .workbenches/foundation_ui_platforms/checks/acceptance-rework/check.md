# Acceptance test rework

The owner requires Lets Begin and Spec by Example for every Foundation user interface (UI) test and component.
This instruction applies to published tests and work in progress.
Read the [workbench goal](../../GOAL.md) and the relevant story, feature, examples and approved plan before work.
Report missing records. Keep existing holds in effect.

## Assignments

| Scope | Worker | Rework issue | Inventory |
| --- | --- | --- | --- |
| Explorer controls and nested cases | attachment_tests | [2795](https://github.com/ewe-studios/ewe_platform/issues/2795) and [Carousel 2793](https://github.com/ewe-studios/ewe_platform/issues/2793) | [Controls](controls.tsv) |
| Other Explorer acceptance tests | accordion_motion | [2796](https://github.com/ewe-studios/ewe_platform/issues/2796) | [Explorer](explorer.tsv) |
| Other packages, examples and templates | accordion_desktop | [2797](https://github.com/ewe-studios/ewe_platform/issues/2797) | [Packages](family.tsv) |

## Required checks for every assignment

1. Match each scenario to its feature and the approved design images.
2. Register each case in its host module. Use normal module declarations.
3. Give each case a fresh fixture. Let the fixture own the driver lifetime.
4. Keep host setup, input and observations together in the driver. Share only general host operations.
5. Write named steps in the domain-specific language (DSL). Keep expected outcomes and assertions in those steps.
6. Call the steps from the scenario. Keep selectors, coordinates and platform operations inside the driver.
7. Exercise the visible control when a scenario requires that action. Check its starting state first.
8. Read results without changing focus or selection. Keep each action and observation in the same session.
9. Use an async test with `#[valtron_test]` for asynchronous work. Record proof for any required thread restriction.
10. Show that an incorrect result fails the test. Correct the implementation and repeat the test.
11. Compare each required host with the approved reference. Attach evidence to the feature.
12. Verify all case names and counts before and after rework. Report missing or skipped cases.

### Example

The [Carousel opening scenario](../../stories/101-carousel/features/03-story.md#scenarios) starts in the gallery.
Display the gallery before selecting the visible Carousel card.
A hidden card with a registered action must fail this check.
A direct call to that action before the desktop opens cannot prove that the card accepts a click.

## Glossary

- UI means user interface.
- DSL means domain-specific language. It expresses the actions and results with the words from the story.
- A fixture owns the test session. A driver translates the steps into host operations.
- A registration site is a source location that declares tests. One macro can create many tests.
- The tab-separated values (TSV) files record the evidence for each assignment.

## How to read the counts

The published source is [58a02ff8a](https://github.com/ewe-studios/ewe_platform/tree/58a02ff8a38d26876c6ee81afe771b233561ad34).
The working source includes local drafts in the assigned foundation_ui worktree on 21 December 2026.
A row marked `both` applies to both sources. Never add the two source totals.
Use the suite path and revision to find the code. A suffix after a number sign identifies a scenario group.

A shared registration error can affect many cases. Repair that registration once and check each dependent case.
A scoped call needs a reason. Its presence alone does not prove that the test fails.
Where evidence says “inspect”, the worker must confirm that finding before editing the code.
A source count does not establish that the test runs or passes.

### Controls

The working tree has 84 top-level control suites and three nested suites.
The published tree has 41 top-level control suites and three nested suites.
All require rework at least for module registration.
The [headless test list](expanded-controls.tsv) accounts for 3,370 published control registrations.
The [separate control target](controls-spec.tsv) adds 130 published registrations from the source.
The two targets account for 3,500 published control registrations.

Nine suites select the detail page before the first desktop frame.
They are Accordion, Alert Dialog, Attachment, Avatar, Badge, Breadcrumb, Button, Calendar and Carousel.
The simulated Alert path also selects the detail page before display and repaints snapshots.
Bubble selects the Messages category first and opens Bubble after the desktop appears.
Check each scenario for the exact action that it claims to exercise.

The temporary Carousel async probe passes the opening case in both modes.
The probe does not establish thread requirements for other tests.

The [working control target](working-controls-spec.tsv) registers 276 scenarios with two fixtures each.
That gives 552 registrations for this target. The cached headless executables use older Carousel and Attachment cases.
Do not substitute those counts for the complete working tree.

## Scenario boundary

A scenario calls only named DSL steps. Apply this rule to each statement, including statements between steps.
A scenario can await a named step. It cannot call a control, driver, fixture, or host helper directly.
Keep expected values, assertions, and the sequence of low-level operations in the DSL.
A driver performs the requested operation and returns the observation.
A separate DSL file does not prove that a scenario follows this rule.

- Accordion, `new_tag_outline`, calls `self.reads` and then reads the outline and fill through `self.0`.
  Move both observations and the expected colors into a named outcome step.
- Table, `hover_default`, calls `self.highlight` and then uses `self.0.hover("panel-title")`.
  Name the action that moves the pointer away. Check the restored rows in a separate outcome step.

Review calls through aliases and tuple fields. Check generated cases as well as handwritten cases.
Keep the visible control action in the driver and the choice of action in the DSL.

## Rework queue on 21 December 2026

The table counts work items. A work item can cover a suite, a scenario group, or shared test code.
Each worker also owns every mixed file in that assignment. Separate internal checks from user actions before changing those files.

| Assignment | Working | Published |
| --- | ---: | ---: |
| Controls | 87 | 44 |
| Other Explorer cases and support | 209 | 204 |
| Other packages and templates | 66 | 66 |
| Mixed files for separation | 11 | 11 |
| Total assigned | 373 | 325 |

The other Explorer items include 1,292 working registrations and 1,061 published registrations.
The other packages include 289 Rust registrations, 18 Apple test methods, three browser scripts and one template scenario.
Eleven mixed files contain 114 additional registrations. Their worker must separate internal tests from acceptance cases.
The [lower-level inventory](family-outside.tsv) records the remaining checks outside acceptance.
Rows marked `outside` in the Explorer inventory have the same meaning.

The counts describe the audit scope. They do not indicate a failure of each product behavior.
Keep the photo Gallery implementation on hold. Its test findings stay in the queue.

## Direct calls inside scenarios

These findings belong to the queues above. Count each shared scenario body once before host registration.
Do not add these counts to the registration totals.

The [Explorer review](explorer-boundary.tsv) finds 13 affected scenario bodies in each revision.
Three call host operations between named steps. Ten call host operations after the steps.
The file lists helper functions separately. A helper can call a driver when the helper implements the named step.
Check that each such operation belongs to that step.

For example, the browser language scenario calls `driver.capture_story` between two named checks.
Move the capture into the named observation step. Keep the file name and focus checks visible in the scenario.

The [other package review](family-boundary.tsv) finds 38 affected bodies among 66 annotated scenarios.
The photo Gallery accounts for 34. The checkbox and Linux inspection cases account for four.
The review separates driver calls, host selectors and inline assertions.

### Control scenarios

The [suite totals](controls-boundary.tsv) link findings to the [individual scenario bodies](controls-boundary-bodies.tsv).
Count a written macro body once. A single body can register many cases.
An await on a named step is valid. The await column identifies asynchronous code for review.

| Source | Written bodies | Direct calls | Raw assertions | Both problems | Either problem |
| --- | ---: | ---: | ---: | ---: | ---: |
| Working | 1,621 | 645 | 541 | 400 | 786 |
| Published | 628 | 145 | 113 | 86 | 172 |

These findings identify code for rework. A clear row for these two checks does not establish full compliance.
