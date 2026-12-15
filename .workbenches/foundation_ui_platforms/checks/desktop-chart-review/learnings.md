# Chart review findings

## 15 December 2026

The previous panel showed one sample per family. A family check could pass while a second radar series was missing.
The [historical desktop checks](https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs) now locate each card and compare the painted marks.

- A signed bar starts at zero. Compare the first horizontal coordinate of the positive and negative bars.
- A radar update moves the Tuesday point. Compare the other points and the complete prior series before and after the update.
- The desktop guide uses a mark name to find its text. Decorative gradient bands need separate names without matching text.
- The headless desktop exposes path positions. The public drawing data supplies color and opacity for a separate check.
- The detail viewport can lack a tracked scroll handle. A desktop scroll event reaches the plot without that handle.
- The capture tool creates a new surface. Pass the measured scroll offset to the capture step.

The old flow chart showed a single transfer of 6.
The [source fixture](fixtures/README.md) gives automotive revenue of 82,056,000,000 in 2025 and 87,604,000,000 in 2024.
Each report has 13 distinct nodes and 12 positive flows. Each flow names an existing source and destination.
The test checks each report separately because both reports use the same node keys.

The [results](progress.md) distinguish layout checks, guide input, accessible text and pending image comparisons.

## 16 December 2026

A chart guide can provide the first mark for pointer input.
The desktop driver saves the point while Home shows that guide.
The hover scenario uses that point after Right and Escape.

The signed example uses a visit summary name that differs from the other plot summaries.
The desktop adapter resolves the name from the chart choice.
The annual report tests use the year with the income item and the flow.
The year keeps labels for matching node keys in their own report.
The [migration map](../explorer-test-migration/chart-interactions.md) lists the shared results and renderer measurements.

An exact test list checks that retirement removes only the original names.
A fault run checks the assertion location for each captured result.
The clean renderer check exercises both modes inside one test.
A fault for one mode leaves the other mode active so the test can reach the selected check.
