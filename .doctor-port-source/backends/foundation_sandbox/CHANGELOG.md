# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.8](https://github.com/ewe-studios/ewe_platform/compare/foundation_sandbox-v0.0.2...foundation_sandbox-v0.0.8) - 2026-12-02

### Added

- *(deployment)* give a no-substrate sandbox its own provider id
- *(agent-rpc,sandbox)* host the agent runtime in a DO and a Worker ([#1377](https://github.com/ewe-studios/ewe_platform/pull/1377))
- *(agent)* local dispatch, agent paths and the Worker-local substrate
- *(sandbox)* add the no-substrate deployment option
- *(sandbox)* give a nested host its KVM device and image
- *(platform)* move the common API types to a lean crate
- *(sandbox)* add the nested driver and its contract
- *(sandbox)* serve the control role from the slave
- *(platform)* add the Docker sandbox provider
- *(sandbox)* add the Docker driver and its container control
- *(sandbox)* add the programs, the RPC server and the Provider facade

### Fixed

- *(sandbox)* keep the accepted vsock connection blocking
- *(sandbox)* build on Windows and keep the macOS sparse copy
- *(sandbox)* keep the holes when a reflink is not possible
- *(sandbox)* set each accepted slave connection non-blocking
- *(sandbox)* mount /proc before the slave reads the kernel command line
- *(sandbox)* resolve a guest program inside the guest root
- *(sandbox)* map the host user before the user namespace exists
- *(sandbox)* compare the child's parent with the process that spawned it
- *(sandbox)* bind the mounted kernel file systems into the guest root
- *(sandbox)* leave the network interface mtu unset
- *(ci)* make the sandbox e2e workflows meaningful and green ([#1427](https://github.com/ewe-studios/ewe_platform/pull/1427))
- *(sandbox)* exit the reused substrate at every stop
- *(sandbox)* drive the Worker host work from the request, not a detached future
- *(sandbox)* keep a Worker container getter from aborting the wasm module
- *(sandbox)* run the exec and file background tasks on the host ([#1404](https://github.com/ewe-studios/ewe_platform/pull/1404))
- *(sandbox)* run the container promises on the host coroutine (#1293, #1308, #1309, #1310)
- *(sandbox)* make the crate's clippy runs pass -D warnings ([#1387](https://github.com/ewe-studios/ewe_platform/pull/1387))
- *(sandbox)* attach the per-launch substrate of the record ([#1388](https://github.com/ewe-studios/ewe_platform/pull/1388))
- *(sandbox)* name the local container port limit ([#1221](https://github.com/ewe-studios/ewe_platform/pull/1221))
- *(sandbox)* stop the child that sent Shutdown ([#1281](https://github.com/ewe-studios/ewe_platform/pull/1281))
- *(sandbox)* cover DriverId::None and keep the clippy checks green
- *(sandbox)* keep the restore clippy-clean
- *(sandbox)* use the typed slave client on Cloudflare
- *(examples)* make the Cloudflare demo chat, exec and evidence work live
- *(sandbox)* run the slave calls with a direct host fetch
- *(sandbox)* run slave Info and Prepare on the host
- *(sandbox)* defer create record writes to the host
- *(ci,sandbox)* stop the nested test flake and give the durable gate protoc
- *(sandbox)* make the create response stream Send on wasm
- *(sandbox)* read the create deadline through one accessor
- *(sandbox)* stop changing the mode of an existing work directory
- *(sandbox)* a wasm Worker validates an absolute guest path ([#1075](https://github.com/ewe-studios/ewe_platform/pull/1075))
- *(sandbox)* clear the four pre-existing clippy defects
- *(sandbox)* wait for the built Worker before the Cloudflare tests
- *(sandbox)* name the value in a workdir or guest-path error
- *(sandbox)* treat an empty workdir as the guest default
- *(sandbox)* address the slave lint findings
- *(sandbox)* keep the nested driver out of the automatic choice
- *(sandbox)* the default root file system task owns its store
- *(sandbox)* the default image needs the Firecracker driver

### Other

- Format the merged files and fix a stray brace in the sandbox file tests
- Merge origin/experiment/wrangler-processes into the consolidated branch
- *(sandbox)* skip the container create the local runtime ends
- *(sandbox)* skip the Cloudflare scenario the local runtime stops
- *(sandbox)* show the guest vsock accept loop is alive
- *(sandbox)* name the side a second guest call waits on
- *(sandbox)* resolve a relative path in the work directory
- *(sandbox)* make the serve and slave waits deterministic
- *(sandbox)* treat a zombie as an ended process
- *(sandbox)* skip a product scenario the local runtime stops
- *(sandbox)* name the namespace helper error
- *(sandbox)* apply rustfmt to the namespace helper and its test
- *(sandbox)* prove idle connections leave the pool free
- *(sandbox)* prove the kernel mount precedes the command line read
- *(sandbox)* resolve a guest program link inside the guest root
- *(sandbox)* prove the helper reads the host identity first
- *(sandbox)* prove a process identifier 1 parent is alive
- *(sandbox)* name the mounted file systems as bind sources
- *(sandbox)* prove the network request leaves mtu unset
- *(agent-rpc,sandbox)* fix the strict Clippy assertions
- Merge remote-tracking branch 'origin/fix/sse-followups' into integration/spec92-final
- Merge fix/create-storage into integration/spec92-final
- Merge branch 'fix/wasm-sse-park' into fix/create-storage
- *(netio)* prove the wasm SSE promise wakes a parked valtron task
- Merge remote-tracking branch 'origin/fix/linux-clippy' into fix/create-storage
- *(sandbox)* apply rustfmt to the probe seam
- *(serve)* widen the error-mapping client deadline
- *(sandbox)* prove the create task defers its record writes
- Merge remote-tracking branch 'origin/master' into fix/create-cpu
- *(sandbox)* allow the unused pool helper when artifacts are off
- *(sandbox)* ignore the two flaky nested stop tests
- *(sandbox)* skip the two-container Cloudflare tests by default
- Merge remote-tracking branch 'origin/fix/create-readiness' into integration/spec92-closure-2
- Merge remote-tracking branch 'origin/master' into fix/create-readiness
- *(sandbox)* count the create wake and prove no-wake streams end
- *(sandbox)* carry the create engine wake through the type erasure
- Merge remote-tracking branch 'origin/fix/cloudflare-create-timeout' into integration/spec92-closure
- Merge remote-tracking branch 'origin/fix/cloudflare-create-timeout' into integration/spec92-closure
- Merge remote-tracking branch 'origin/fix/sandbox-follow-ups' into integration/spec92-closure
- Merge remote-tracking branch 'origin/master' into fix/sandbox-follow-ups
- *(sandbox)* the firecracker driver tests need the testing feature
- Merge remote-tracking branch 'origin/spec77/f11-nested-sandboxes' into HEAD
- *(sandbox)* add the nested sandbox end-to-end tests
- *(sandbox)* record the Cloudflare limit for nested sandboxes
- *(sandbox)* cover the Docker driver and its container control
- *(release)* sync the requirements after merging the feature chain
- Merge spec77/f05-firecracker-driver into master
- Merge spec77/f04-firecracker-api-client into master
- Merge spec77/f03-guest-artifacts into master
- Merge master (Foundation UI v2, foundation_ci) into feature 03
- Merge master into the combined Todo and browser work

### Added

- `SlaveLimits::input_pipe_bytes` bounds the standard-input pipe, so back pressure follows configuration and not the system default.
