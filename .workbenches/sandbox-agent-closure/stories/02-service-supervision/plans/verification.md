# Verify service supervision

Follow the [existing feature](../features/09-supervisor.md) and [specification 92](../../../../../specifications/92-sandbox-and-agent-rpc-closure/features/09-registrar-supervision/feature.md).

1. Check valid and invalid service declarations.
2. Verify that readiness changes the service report.
3. Check restart limits and delays after repeated failures.
4. Stop the entry and check that each child exits.
