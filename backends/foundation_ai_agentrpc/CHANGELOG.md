# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.5](https://github.com/ewe-studios/ewe_platform/compare/foundation_agent_rpc-v0.0.4...foundation_agent_rpc-v0.0.5) - 2026-12-02

### Added

- *(agent-rpc)* inject the archive sealer on the Worker host
- *(agent-rpc)* seal each history archive object with the KMS envelope
- *(agent-rpc,sandbox)* host the agent runtime in a DO and a Worker ([#1377](https://github.com/ewe-studios/ewe_platform/pull/1377))
- *(demo)* run the agent host in the sandbox Durable Object
- *(agent)* local dispatch, agent paths and the Worker-local substrate
- *(context)* derive the async timer from the context clock

### Fixed

- *(agent-rpc)* persist the text delivery in the Worker host
- *(agent-rpc)* give every turn one terminal event
- *(demo)* run the OpenRouter turn through the model catalog

### Other

- Merge origin/fix/highs-core into the consolidated branch
- Merge remote-tracking branch 'origin/fix/highs-kms' into fix/master-red
- Merge remote-tracking branch 'origin/master' into refactor/cloudflare-group
- group the Cloudflare crates under backends/cloudflare
- *(agent-rpc,sandbox)* fix the strict Clippy assertions
- Merge fix/ws-agentrpc into integration/workstreams
- *(agent-rpc)* apply rustfmt to the Worker config and archive test
- *(agent-rpc)* keep the archive seal step in one helper
- Merge feat/cf-demo-matrix into integration/spec92-final
- *(agent-rpc)* build the archive tests only with multi
- *(agent)* register the local dispatch test target
- *(agent-rpc)* wrap the model feature cfg list
- Merge master and preserve reactor registration guarantees
- Merge master and retain native release safeguards
- Refresh the nested workspace locks
- Merge master into resume/combined
- Merge origin/master into spec-durable-streams
- Merge origin/master into spec-durable-streams
- *(agent-rpc)* drop the unused Env from guarded_turn
- Merge master into the combined Todo and browser work

## [0.0.3](https://github.com/ewe-studios/ewe_platform/releases/tag/foundation_agent_rpc-v0.0.3) - 2026-11-24

### Added

- *(agent-rpc)* gate the server to Unix and re-enable the Windows run
- *(netio)* stream wasm response bodies and use the exchange client (spec 85 T1, T2)

### Fixed

- *(http)* answer 405 with Allow for a known path and a wrong method

### Other

- spec 82: add the enrollment TLS client config
- spec 82: add the registration registry and the enrollment proof API
- spec 57: finish social login end to end
- spec 81: add RSA-PSS secrets and the client revocation check
- spec 81: implement signed secrets, key loading and client auth providers
- spec 88 feature 03: cover the connectrpc runtime on the wasm hosts
- spec 88 feature 02: prove the foundation_http wasm runtimes
- Merge spec 87: mutual TLS
- spec 84: context injection ([#679](https://github.com/ewe-studios/ewe_platform/pull/679))
- spec 89: one compile-time MIME table (draft) ([#656](https://github.com/ewe-studios/ewe_platform/pull/656))
- spec 76 completion, spec 80 (transport and migration groups), and the bindgen/syn fix ([#631](https://github.com/ewe-studios/ewe_platform/pull/631))
- split spec 65 into focused specifications; Cloudflare control moves to spec 77 ([#553](https://github.com/ewe-studios/ewe_platform/pull/553))
- Spec 65 feature 01: foundation_agent_rpc, an agent RPC model server (Connect/gRPC/gRPC-Web, token → mTLS) ([#126](https://github.com/ewe-studios/ewe_platform/pull/126))
