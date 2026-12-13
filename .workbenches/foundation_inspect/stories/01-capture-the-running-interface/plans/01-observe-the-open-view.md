# Measure and replay an open view

Use the [existing feature](../features/01-observe-the-open-view.md) and [approved architecture](../../../../../specifications/runtime-design-checks.md).
The [verification record](../../../verification.md) identifies the existing host checks.
This plan covers measurements and rule results. It introduces no visual changes.

## Observation flow

```mermaid
flowchart LR
    A[Open named view] --> B[Capture snapshot A]
    B --> C[Evaluate with explicit settings]
    A --> D[Edit the view]
    D --> E[Capture snapshot B]
    E --> F[Evaluate the changed view]
    B --> G[Replay snapshot A]
```

The second capture leaves the first snapshot available for replay.

## Check the selected surface

- Browser observers collect ordered headings and body text from the live page. Capture again after correcting a heading.
- Desktop observers report the selected window, named text, bounds and image scope. Keep the coordinate system and scale.
- Apple mobile and Android observers retain reports and captures from each device test.
- A native text measurement cannot prove heading order. Return `unknown` when the observer supplies no heading levels.

## Incomplete list evidence

[Issue 1885](https://github.com/ewe-studios/ewe_platform/issues/1885) covers the em dash rule.
The browser collector counts separators in lists. A scan limit can leave that count incomplete.
The evaluator needs complete evidence before it subtracts separators from the total.

1. Reproduce a short scan in the list and in the nested term search.
2. Expose the limits through the collector settings. Preserve current defaults.
3. Record which limit stops the scan. Keep the partial measurements for replay.
4. Return `unknown` with a reason when the incomplete count prevents evaluation.
5. Compare each limit with a complete scan at the boundary. Do not mark a complete scan as partial.
6. Replay the original snapshot after increasing the limit. The old result must remain reproducible.
7. Verify matching results in each supported evaluator. Keep previously recorded snapshots readable.

Use the [release checks](../../../RELEASE.md) for the remaining rules. Record each rule's source and coverage separately.

## Visible Mac browser test with independent input

The owner approves this plan update and the Mac proof on 13 December 2026.
The proof uses a dedicated browser fixture and the existing Gallery design references. Routine Mac acceptance runs headless.

```mermaid
flowchart LR
  A[Observe active app and pointer] --> B[Start Chrome without activation]
  B --> C[Draw a pointer inside the test page]
  C --> D[Send page input and verify results]
  A --> E[Stop on focus or pointer change]
  E --> F[Close only the test browser]
  D --> F
```

The test marker stays inside the test page. The system pointer stays under the owner's control.

1. Use a Rust server fixture and a fresh temporary Chrome profile.
2. Observe the frontmost process, focused window when available, and pointer position before launch.
3. Start Chrome without activation. Keep the page visible on the same Mac desktop.
4. Draw a distinct pointer inside the fixture. Capture its position before and after movement.
5. Send hover, click and text through the browser protocol only. Check exact event counts and text in the fixture.
6. Observe focus and the system pointer throughout launch, input and shutdown. Never record the owner's keystrokes.
7. Stop on interference or loss of monitoring. Never restore the pointer by moving it.
8. Close only the test process. Keep the result and page captures in the assigned worktree.

A pass requires a visible Chrome window, unchanged owner focus and pointer, and correct page events.
A hidden window or a focus change fails the proof. Report any missing evidence.
Keep headless automation available for hosted builds. This proof covers only the Mac browser driver.

### Mac proof result on 13 December 2026

The headless protocol check passes on Chrome 158. It confirms support for creating a target without requesting focus.
The local-only fixture in `backends/foundation_browser/tests/mac_pointer.rs` stops before target creation when the system pointer moves.
The guard cannot identify the cause. It detects no change of the active application before it stops.
No page receives test input. The run produces no pointer captures. The visible proof remains open.
The local guard log is `.gallery-acceptance.local/mac-pointer-proof-20261213-211359/guard.log`.
The local test log is `.gallery-acceptance.local/mac-pointer-guarded-demo.log`.
The controller must distinguish a stopped run from a pass. A protocol capability alone cannot prove focus safety.

Review the [shared driver plan](shared-driver.md) before changing the host adapters.
