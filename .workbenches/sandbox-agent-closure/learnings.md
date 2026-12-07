# Verification findings

Check individual test steps when a workflow permits a credential skip.
The December 6 live key management workflow succeeds while the live test step skips.
[Workflow evidence](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909)

The failed product stream request times out at the default five-second response-header limit.
The Worker finishes container creation before it sends response headers.
The earlier hosted proof records a successful cold create in 23.8 seconds.
That proof also records the first command exceeding five seconds.
Use separate boot and call budgets from the Worker configuration.
[Earlier hosted proof](https://github.com/ewe-studios/ewe_platform/pull/1144)
