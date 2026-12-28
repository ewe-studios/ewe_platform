# Foundation component review on 21 December 2026

The [component list](components.tsv) covers 118 stories at revision [6c17f8717](https://github.com/ewe-studios/ewe_platform/commit/6c17f87172e20451faf3b4fce9425924a456e609).
Read each tab-separated file from this revision. Line numbers can change in later revisions.

## Compare the example with Kit

- Ten pages have confirmed differences. Start with ColorPicker and its shared Color Select fields.
- Twenty-seven stories have evidence for some outcomes. Clipboard has a separate branch.
- Check 53 other pages against the original source. Check 27 shared examples in their host pages.
- Record each actual outcome by delivery mode and platform. A source link alone cannot establish behavior.

## Check executable examples

The [review list](review.tsv) flags 549 of 1,019 identified scenario bodies for manual review.
The scan looks for unnamed statements, missing or unordered steps, direct operations and assertions.
The flags can overlap. A helper or a generated test can require a separate check.
The scan cannot prove that the other bodies pass.
The list includes the separate photo gallery. Its hold remains in effect.

1. Read the [acceptance rules](../check.md) and the matching story.
2. Check the [unresolved file references](references.tsv). The scan finds 48 distinct paths across 33 stories.
3. Verify each registration and driver. Check the test list before and after each repair.
4. Keep setup and measurement in drivers. Compare observations in named steps.
5. Run the examples and record each failure, skip and pass.

Track control repairs in [2795](https://github.com/ewe-studios/ewe_platform/issues/2795).
Track other Explorer repairs in [2796](https://github.com/ewe-studios/ewe_platform/issues/2796).
Track other packages in [2797](https://github.com/ewe-studios/ewe_platform/issues/2797).

## Follow calls from named steps

The [step review](step-paths.tsv) identifies 311 step names in 37 suites for inspection.
These names can overlap the earlier list of scenario bodies. Do not add the two counts.
The scan follows helper names that have one definition in the suite.
A name match alone cannot prove which method runs. Check the actual call before editing.

- Check each Given or When step that calls another phase or checks an outcome.
- Check each Then step that changes the system or asks the driver for new data.
- Keep the observation from the action. Compare it in an explicit Then step.
