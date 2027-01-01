# Progress

Updated: 2027-01-01

## Active unit

Story 01 (`01-http-middleware-and-routing`) completed and verified. Stories 02 and 03a are running verification tests.

## Current step

Committing and pushing verified Story 01 (`foundation_http`) and all six workbench stories to branch `foundation-api-surface`.

## Done

- Authored all six stories, Gherkin features, and technical plans in `.workbenches/foundation-api-surface/stories/`.
- Implemented Story 01 (`foundation_http`): `RouteParams`, protocol-safe async `HttpMiddleware`, H1/H2/H3/CF/Web dispatch parity, CORS response headers, streaming `CompressionMiddleware`, response status/duration `LoggerMiddleware`, `CsrfMiddleware`, and `spec-by-example` acceptance/unit/integration tests.
- Verified Story 01 live across default, `wasm-test`, and `quic,brotli` features.

## Next

- Review, verify, commit, and push Story 02 (`foundation_connectrpc`) and Story 03a (`foundation_jsonschema`).
- Launch Story 03b (`foundation_mcp`), Story 04 (`foundation_cloudflare_ext`), Story 05 (`foundation_codegen`/`foundation_codegentools`), and Story 06 (`foundation_logging`/`foundation_netio`).

## Blockers

- None.

## Last check report

- Check: `cargo test -p foundation_http` (default, `--features wasm-test`, and `--features quic,brotli`)
- Result: pass
- Evidence: exit 0; all default, 48 `wasm-test`, and 14 `quic,brotli` middleware acceptance and unit tests passed live.
