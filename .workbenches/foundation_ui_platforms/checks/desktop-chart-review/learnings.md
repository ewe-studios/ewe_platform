# Chart review findings

## 15 December 2026

The previous panel showed one sample per family. A family check could pass while a second radar series was missing.
The [desktop checks](../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs) now locate each card and compare the painted marks.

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
