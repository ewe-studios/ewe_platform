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
