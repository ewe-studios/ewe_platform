# Release conditions for inspection

Apply these checks to each row of the [rule catalog](coverage.md).
The [architecture](../../specifications/runtime-design-checks.md) defines measurement fields and result states.

1. Match the 62 source identifiers once each. Preserve rule severity, exemptions, attribution and thresholds.
2. Test a clear result, a finding, a boundary and missing evidence.
3. Record the named target, surface, settings, application state, units and measurement source.
4. Compare status, severity, target, measurements and reasons across each supported evaluator.
5. Capture a live edit. Replay the earlier snapshot and reproduce the earlier result.
6. Verify that partial collection reports the reason and that missing evidence cannot create a false pass.
7. Check browser inspection without a compiled rule engine. Verify that release applications make no tooling requests.
8. Collect live evidence for each supported native host. Keep unavailable observations explicit.
9. Verify that measurement adds no visible markers and captures only the requested region.
10. Link the evidence and remaining gaps in the [verification record](verification.md).

Use `unknown` when required evidence is missing. Use `not-applicable` when the rule has no meaning on that surface.
Record the reason in either case. A browser result cannot establish native support.
